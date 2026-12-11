//! 只操作隔离 GPUI 窗口，覆盖标签快捷键的输入边界与组编辑 Enter。
use super::*;
use crate::state::tab_groups;

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&'static str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    go(handle, entity, root, cx).await?;
    key(handle, "cmd-t", cx)?;
    go(handle, entity, root, cx).await?;
    let original = inspect(handle, entity, cx, |this, _, _| this.tab().id)?;
    key(handle, "ctrl-tab", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.tab().id)? != original,
        "Ctrl+Tab did not switch from the file pane"
    );
    key(handle, "ctrl-shift-tab", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.tab().id)? == original,
        "Ctrl+Shift+Tab did not restore the original tab"
    );
    completed.push("forward-and-backward-tab-shortcuts-switch-file-pane-tabs");

    key(handle, "cmd-f", cx)?;
    text(handle, "alpha", cx)?;
    let search = inspect(handle, entity, cx, |this, _, cx| {
        (
            this.tab().id,
            this.search_input.read(cx).value().to_string(),
        )
    })?;
    for chord in ["ctrl-tab", "ctrl-shift-tab"] {
        key(handle, chord, cx)?;
        ensure!(
            inspect(handle, entity, cx, |this, window, cx| {
                (
                    this.tab().id,
                    this.search_input.read(cx).value().to_string(),
                ) == search
                    && this.search_input.focus_handle(cx).is_focused(window)
            })?,
            "{chord} stole a file-search input: before={search:?}, after={:?}",
            inspect(handle, entity, cx, |this, _, cx| (
                this.tab().id,
                this.search_input.read(cx).value().to_string()
            ))?
        );
    }
    completed.push("file-search-retains-tab-text-and-focus-for-both-chords");

    key(handle, "cmd-l", cx)?;
    let path = inspect(handle, entity, cx, |this, _, cx| {
        (this.tab().id, this.path_input.read(cx).value().to_string())
    })?;
    key(handle, "ctrl-tab", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, window, cx| {
            this.path_editing
                && (this.tab().id, this.path_input.read(cx).value().to_string()) == path
                && this.path_input.focus_handle(cx).is_focused(window)
        })?,
        "tab navigation interrupted path editing"
    );
    key(handle, "escape", cx)?;
    completed.push("path-editing-keeps-its-existing-tab-and-input-boundary");

    key(handle, "cmd-,", cx)?;
    click(handle, "settings-search", cx)?;
    text(handle, "verticalTabs", cx)?;
    let settings = inspect(handle, entity, cx, |this, _, cx| {
        (
            this.tab().id,
            this.settings_section,
            this.form["settings-search"].read(cx).value().to_string(),
        )
    })?;
    for chord in ["ctrl-tab", "ctrl-shift-tab"] {
        key(handle, chord, cx)?;
        ensure!(
            inspect(handle, entity, cx, |this, window, cx| {
                this.page == Page::Settings
                    && (
                        this.tab().id,
                        this.settings_section,
                        this.form["settings-search"].read(cx).value().to_string(),
                    ) == settings
                    && this.form["settings-search"]
                        .focus_handle(cx)
                        .is_focused(window)
            })?,
            "{chord} navigated away from the settings input"
        );
    }
    completed.push("settings-search-retains-page-category-text-and-tab");
    Ok(())
}

pub(super) async fn group_editor(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&'static str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    go(handle, entity, root, cx).await?;
    click(handle, "toggle-vertical-tabs", cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    click(handle, "vertical-new-group", cx)?;
    click(handle, "tab-group-name", cx)?;
    key(handle, "cmd-a", cx)?;
    text(handle, "Keyboard group", cx)?;
    let id = inspect(handle, entity, cx, |this, _, _| this.tab().id)?;
    key(handle, "ctrl-tab", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.tab().id == id
            && this.dialog == Some(Dialog::TabGroup))?,
        "modal group editor lost the original tab"
    );
    key(handle, "enter", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            this.dialog.is_none()
                && this.tabs.len() == 1
                && this.tab().id == id
                && this
                    .tab()
                    .group
                    .as_ref()
                    .is_some_and(|group| group.borrow().name == "Keyboard group")
                && tab_groups::groups(&this.tabs).len() == 1
        })?,
        "Enter did not save exactly one group through the name input"
    );
    completed.push("name-input-enter-saves-one-group-without-replacing-the-tab");

    click(handle, "vertical-new-group", cx)?;
    click(handle, "tab-group-name", cx)?;
    key(handle, "cmd-a", cx)?;
    text(handle, "   ", cx)?;
    key(handle, "enter", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            this.dialog == Some(Dialog::TabGroup)
                && this.dialog_error.is_some()
                && this
                    .tab()
                    .group
                    .as_ref()
                    .is_some_and(|group| group.borrow().name == "Keyboard group")
                && tab_groups::groups(&this.tabs).len() == 1
        })?,
        "invalid name submitted by Enter changed the existing group"
    );
    key(handle, "escape", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.dialog.is_none()
            && this.tab().id == id
            && tab_groups::groups(&this.tabs).len() == 1)?,
        "cancelling the invalid group edit changed tab or group ownership"
    );
    completed.push("invalid-enter-stays-in-editor-and-cancel-keeps-the-existing-group");
    Ok(())
}
