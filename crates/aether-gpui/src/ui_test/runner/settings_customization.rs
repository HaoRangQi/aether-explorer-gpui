use super::*;
use aether_core::settings::shortcuts::SHORTCUTS;

async fn reveal(
    handle: AnyWindowHandle,
    section: usize,
    id: impl Into<ElementId>,
    cx: &mut AsyncApp,
) -> Result<()> {
    category_settings::reveal_setting(handle, section, id, cx)?;
    polish::frames(handle, cx, 8).await
}

async fn edit_new_tab(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let index = SHORTCUTS
        .iter()
        .position(|command| command.id == "newTab")
        .unwrap();
    reveal(handle, 2, ("shortcut-key", index), cx).await?;
    click(handle, ("shortcut-key", index), cx)?;
    key(handle, "cmd-alt-y", cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    ensure!(
        inspect(
            handle,
            entity,
            cx,
            |this, _, _| this.settings.values["shortcutOverrides"]["newTab"]
                == json!(["alt-cmd-y"])
        )?,
        "recorded shortcut was not saved: {:?}",
        inspect(handle, entity, cx, |this, _, _| (
            this.settings.values["shortcutOverrides"].clone(),
            this.shortcut_error.clone()
        ))?
    );
    Ok(())
}

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    go(handle, entity, root, cx).await?;
    handle.update(cx, |_, window, _| window.resize(size(px(1200.), px(800.))))?;
    let first = root.join("Custom One.app");
    let second = root.join("Custom Two.app");
    std::fs::create_dir(&first)?;
    std::fs::create_dir(&second)?;
    entity.update(cx, |this, cx| {
        this.set_setting(
            "terminalOptions",
            json!(["Terminal", "iTerm", first, second]),
            cx,
        );
        this.set_setting("mode", json!("light"), cx);
    });
    settings_controls::saved(handle, entity, cx).await?;
    click(handle, "settings", cx)?;
    click(handle, ("settings-section", 1usize), cx)?;
    polish::frames(handle, cx, 30).await?;
    reveal(handle, 1, ("terminal-choice", 0usize), cx).await?;
    let choose = theme_menus::bounds(handle, "terminal-choose-app")?;
    ensure!(
        choose.size.width >= px(400.),
        "Choose another app is not a full-width button"
    );
    for index in 1..4usize {
        let chip = theme_menus::bounds(handle, ("terminal-option-chip", index))?;
        let select = theme_menus::bounds(handle, ("terminal-choice", index))?;
        let remove = theme_menus::bounds(handle, ("terminal-remove", index))?;
        ensure!(
            select.left() >= chip.left()
                && select.right() <= remove.left()
                && remove.right() <= chip.right()
                && select.top() >= chip.top()
                && select.bottom() <= chip.bottom()
                && remove.top() >= chip.top()
                && remove.bottom() <= chip.bottom(),
            "terminal name and remove button must share one enclosing capsule: {chip:?} / {select:?} / {remove:?}"
        );
    }
    click(handle, ("terminal-choice", 2usize), cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    click(handle, ("terminal-choice", 0usize), cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    click(handle, ("terminal-choice", 3usize), cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    ensure!(
        inspect(
            handle,
            entity,
            cx,
            |this, _, _| this.settings.values["terminalOptions"]
                .as_array()
                .unwrap()
                .len()
                == 4
        )?,
        "switching terminals removed historical choices"
    );
    click(handle, ("terminal-remove", 3usize), cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .settings
            .string("terminalApp")
            == "Terminal"
            && this.settings.values["terminalOptions"]
                .as_array()
                .unwrap()
                .len()
                == 3)?,
        "removing the active choice did not fall back to Terminal"
    );
    click(handle, ("terminal-remove", 1usize), cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    ensure!(
        theme_menus::bounds(handle, ("terminal-remove", 0usize)).is_err(),
        "system Terminal exposed a remove button"
    );
    polish::capture(handle, "terminal-options-light", cx)?;
    completed.push("terminal-options-survive-switching-allow-removal-and-protect-system-terminal");

    click(handle, ("settings-section", 2usize), cx)?;
    polish::frames(handle, cx, 30).await?;
    let index = SHORTCUTS
        .iter()
        .position(|command| command.id == "newTab")
        .unwrap();
    reveal(handle, 2, ("shortcut-key", index), cx).await?;
    let first_row = theme_menus::bounds(handle, ("shortcut-row", 0usize))?;
    let next_row = theme_menus::bounds(handle, ("shortcut-row", 1usize))?;
    let second_line = theme_menus::bounds(handle, ("shortcut-row", 2usize))?;
    ensure!(
        first_row.size.height <= px(40.)
            && (next_row.top() - first_row.top()).abs() < px(1.)
            && next_row.left() > first_row.right()
            && second_line.top() - first_row.top() <= px(40.)
            && theme_menus::bounds(handle, ("shortcut-key", index))?
                .size
                .width
                <= px(112.),
        "shortcut rows must use two compact columns at 1200: {first_row:?} / {next_row:?}"
    );
    click(handle, ("shortcut-key", index), cx)?;
    let before = inspect(handle, entity, cx, |this, _, _| this.tabs.len())?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.shortcut_edit
            == Some("newTab"))?,
        "shortcut button did not enter recording mode"
    );
    key(handle, "cmd-w", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .shortcut_error
            .is_some()
            && this.tabs.len() == before
            && this.settings.values["shortcutOverrides"] == json!({}))?,
        "conflicting shortcut ran an action or changed preferences"
    );
    key(handle, "escape", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .shortcut_edit
            .is_none()
            && this.shortcut_error.is_none())?,
        "Escape did not cancel key recording"
    );
    edit_new_tab(handle, entity, cx).await?;
    completed
        .push("shortcut-recorder-blocks-conflicting-actions-and-escape-cancels-without-saving");
    polish::capture(handle, "shortcut-card-light-1200", cx)?;

    click(handle, "settings-back-to-files", cx)?;
    key(handle, "cmd-t", cx)?;
    polish::frames(handle, cx, 8).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.tabs.len() == before)?,
        "old shortcut remained active after rebinding"
    );
    key(handle, "cmd-alt-y", cx)?;
    wait(handle, entity, cx, "new tab from custom shortcut", |this| {
        this.tabs.len() == before + 1
    })
    .await?;
    key(handle, "cmd-w", cx)?;
    go(handle, entity, root, cx).await?;
    key(handle, "cmd-l", cx)?;
    key(handle, "cmd-a", cx)?;
    text(handle, "shortcut input isolation", cx)?;
    key(handle, "cmd-a", cx)?;
    key(handle, "cmd-c", cx)?;
    ensure!(
        inspect(handle, entity, cx, |_, _, cx| cx
            .read_from_clipboard()
            .and_then(|item| item.text()))?
            == Some("shortcut input isolation".into()),
        "rebinding removed native text input shortcuts: {:?}",
        inspect(handle, entity, cx, |this, _, cx| (
            this.path_input.read(cx).value().to_string(),
            cx.read_from_clipboard().and_then(|item| item.text()),
            this.native_clipboard.borrow().read_text().ok().flatten()
        ))?
    );
    key(handle, "escape", cx)?;
    row(handle, entity, "alpha.txt", Modifiers::default(), 1, cx)?;
    key(handle, "shift-/", cx)?;
    wait(
        handle,
        entity,
        cx,
        "shortcut settings instead of dialog",
        |this| this.page == Page::Settings && this.settings_section == 2 && this.dialog.is_none(),
    )
    .await?;
    completed.push("custom-shortcut-replaces-default-at-runtime-and-keeps-text-input-bindings");

    reveal(handle, 2, ("shortcut-reset", index), cx).await?;
    click(handle, ("shortcut-reset", index), cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    ensure!(
        inspect(
            handle,
            entity,
            cx,
            |this, _, _| this.settings.values["shortcutOverrides"] == json!({})
        )?,
        "single shortcut reset failed"
    );
    edit_new_tab(handle, entity, cx).await?;
    reveal(handle, 2, "shortcuts-reset-all", cx).await?;
    click(handle, "shortcuts-reset-all", cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    ensure!(
        inspect(
            handle,
            entity,
            cx,
            |this, _, _| this.settings.values["shortcutOverrides"] == json!({})
                && this.settings.string("mode") == "light"
                && this.settings.values["terminalOptions"]
                    .as_array()
                    .unwrap()
                    .len()
                    == 2
        )?,
        "restore defaults affected unrelated preferences"
    );
    click(handle, "settings-back-to-files", cx)?;
    key(handle, "cmd-t", cx)?;
    wait(handle, entity, cx, "restored new-tab key", |this| {
        this.tabs.len() == before + 1
    })
    .await?;
    key(handle, "cmd-w", cx)?;
    completed.push("individual-and-all-shortcut-resets-restore-runtime-defaults-only");

    click(handle, "settings", cx)?;
    click(handle, ("settings-section", 2usize), cx)?;
    polish::frames(handle, cx, 20).await?;
    edit_new_tab(handle, entity, cx).await?;
    entity.update(cx, |this, cx| this.set_setting("mode", json!("dark"), cx));
    settings_controls::saved(handle, entity, cx).await?;
    handle.update(cx, |_, window, _| window.resize(size(px(900.), px(600.))))?;
    reveal(handle, 2, "shortcuts-reset-all", cx).await?;
    let first_row = theme_menus::bounds(handle, ("shortcut-row", 0usize))?;
    let next_row = theme_menus::bounds(handle, ("shortcut-row", 1usize))?;
    ensure!(
        (next_row.left() - first_row.left()).abs() < px(1.) && next_row.top() > first_row.top(),
        "compact window must keep shortcut labels readable in one column"
    );
    polish::capture(handle, "shortcut-card-dark-900x600", cx)?;
    let store = inspect(handle, entity, cx, |this, _, _| this.services.store.clone())?;
    ensure!(
        store.export_public()?["settings"]["shortcutOverrides"]["newTab"] == json!(["alt-cmd-y"]),
        "shared export omitted the custom shortcut"
    );
    completed
        .push("settings-card-is-scrollable-in-compact-dark-mode-and-exports-the-same-preferences");
    Ok(())
}

pub(super) async fn reload(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "persisted custom settings", |this| {
        this.settings.values["shortcutOverrides"]["newTab"] == json!(["alt-cmd-y"])
            && this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            this.settings.values["terminalOptions"]
                .as_array()
                .is_some_and(|options| options.len() == 2 && options[0] == "Terminal")
        })?,
        "terminal choice removals did not survive restart"
    );
    let before = inspect(handle, entity, cx, |this, _, _| this.tabs.len())?;
    key(handle, "cmd-t", cx)?;
    polish::frames(handle, cx, 8).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.tabs.len() == before)?,
        "restart restored the removed default key"
    );
    key(handle, "cmd-alt-y", cx)?;
    wait(
        handle,
        entity,
        cx,
        "custom shortcut after restart",
        |this| this.tabs.len() == before + 1,
    )
    .await?;
    completed.push("terminal-choice-history-and-runtime-keymap-survive-a-real-process-restart");
    Ok(())
}
