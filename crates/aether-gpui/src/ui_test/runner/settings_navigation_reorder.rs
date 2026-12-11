//! 设置子项导航与直接拖动重排的完整事件路径。
use super::*;

pub(super) fn drag(
    handle: AnyWindowHandle,
    source: &str,
    target: &str,
    cx: &mut AsyncApp,
) -> Result<()> {
    draw(handle, cx)?;
    let from = settings_controls::bounds(handle, source.to_owned())?.center();
    let to = settings_controls::bounds(handle, target.to_owned())?.center();
    tab_windows::drag_events(handle, from, to, true, cx)
}

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    go(handle, entity, root, cx).await?;
    key(handle, "cmd-,", cx)?;
    draw(handle, cx)?;
    ensure!(
        settings_controls::bounds(handle, "settings-subitem-fontFamily").is_err(),
        "settings subitems must start collapsed"
    );
    click(handle, "settings-expand-0", cx)?;
    ensure!(
        settings_controls::bounds(handle, "settings-subitem-fontSize").is_err()
            && settings_controls::bounds(handle, "settings-subitem-colorTextSecondary").is_err(),
        "sidebar must show setting groups rather than individual fields"
    );
    click(handle, "settings-subitem-fontFamily", cx)?;
    polish::frames(handle, cx, 12).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.settings_section == 0)?,
        "typography group did not navigate"
    );
    let font = settings_controls::bounds(handle, "settings-target-fontFamily")?;
    ensure!(
        font.top() >= px(0.) && font.top() < px(800.),
        "typography group did not scroll to its section"
    );
    polish::capture(handle, "settings-group-navigation", cx)?;
    completed.push("collapsed-subitems-show-groups-and-jump-to-typography");

    click(handle, "settings-search", cx)?;
    text(handle, "主要文字", cx)?;
    draw(handle, cx)?;
    click(handle, "settings-search-hit-colorTextPrimary", cx)?;
    polish::frames(handle, cx, 12).await?;
    let color = settings_controls::bounds(handle, "settings-target-colorTextPrimary")?;
    ensure!(
        color.top() >= px(0.) && color.top() < px(800.),
        "field search did not reveal and scroll to the advanced color control"
    );
    completed.push("group-navigation-preserves-precise-field-search-and-advanced-reveal");

    category_settings::select_section(handle, entity, 1, cx).await?;
    category_settings::reveal_setting(handle, 1, "settings-target-listColumns", cx)?;
    ensure!(
        !plugin_rows::present(handle, "list-column-up-name", cx)?
            && !plugin_rows::present(handle, "list-column-down-name", cx)?,
        "list-column settings still expose arrow buttons instead of drag-only ordering"
    );
    completed.push("list-column-settings-use-drag-handles-without-arrow-buttons");
    drag(
        handle,
        "list-column-drag-name",
        "list-column-setting-kind",
        cx,
    )?;
    settings_controls::saved(handle, entity, cx).await?;
    ensure!(
        inspect(
            handle,
            entity,
            cx,
            |this, _, _| this.settings.values["listColumns"]
                == json!(["modified", "size", "kind", "name"])
        )?,
        "column drop did not reorder"
    );
    completed.push("list-columns-drag-reorders-through-settings-cas");

    click(handle, "settings-back-to-files", cx)?;
    draw(handle, cx)?;
    let before = inspect(handle, entity, cx, |this, _, _| {
        (
            this.tab().browser().sort,
            this.tab().browser().descending,
            this.settings.values["listColumnWidths"].clone(),
        )
    })?;
    drag(handle, "list-heading-0-name", "list-heading-0-modified", cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            this.settings.values["listColumns"] == json!(["name", "modified", "size", "kind"])
                && (
                    this.tab().browser().sort,
                    this.tab().browser().descending,
                    this.settings.values["listColumnWidths"].clone(),
                ) == before
        })?,
        "header drag changed sorting or widths, or failed to save column order"
    );
    completed.push("file-header-drag-saves-order-without-changing-sort-or-widths");
    click(handle, "settings", cx)?;

    category_settings::select_section(handle, entity, 2, cx).await?;
    category_settings::reveal_setting(handle, 2, "settings-target-toolbarLayout", cx)?;
    ensure!(
        !plugin_rows::present(handle, "toolbar-up-quick-jump", cx)?
            && !plugin_rows::present(handle, "toolbar-down-quick-jump", cx)?,
        "toolbar settings still expose arrow buttons instead of drag-only ordering"
    );
    completed.push("toolbar-settings-use-drag-handles-without-arrow-buttons");
    entity.update(cx, |this, cx| {
        this.set_setting("toolbarLayout", json!({"hidden":["share","refresh"]}), cx)
    });
    settings_controls::saved(handle, entity, cx).await?;
    drag(
        handle,
        "toolbar-drag-quick-jump",
        "toolbar-setting-file-trays",
        cx,
    )?;
    settings_controls::saved(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            let layout =
                aether_core::settings::toolbar::ToolbarLayout::from_settings(&this.settings);
            layout.ordered()[..3]
                == [
                    aether_core::settings::toolbar::ToolbarItem::AiAssistant,
                    aether_core::settings::toolbar::ToolbarItem::FileTrays,
                    aether_core::settings::toolbar::ToolbarItem::QuickJump,
                ]
                && layout.hidden
                    == [
                        aether_core::settings::toolbar::ToolbarItem::Share,
                        aether_core::settings::toolbar::ToolbarItem::Refresh,
                    ]
                && layout
                    .visible()
                    .contains(&aether_core::settings::toolbar::ToolbarItem::More)
        })?,
        "toolbar drop did not reorder"
    );
    completed.push("toolbar-drag-keeps-visibility-and-saves-order");
    click(handle, "settings-back-to-files", cx)?;
    draw(handle, cx)?;
    ensure!(
        plugin_rows::present(handle, "toolbar-item-more", cx)?
            && !plugin_rows::present(handle, "toolbar-item-share", cx)?
            && !plugin_rows::present(handle, "toolbar-item-refresh", cx)?,
        "reordering changed hidden toolbar entries or hid the permanent More entry"
    );
    click(handle, "settings", cx)?;

    category_settings::select_section(handle, entity, 5, cx).await?;
    category_settings::reveal_setting(handle, 5, "settings-target-resetPreferences", cx)?;
    ensure!(
        settings_controls::bounds(handle, "reset-preferences-global").is_ok(),
        "reset subitem did not resolve inside diagnostics"
    );
    completed.push("reset-search-and-subitem-target-privacy-page");
    Ok(())
}
