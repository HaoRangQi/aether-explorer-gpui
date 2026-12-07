use super::*;

// 用户截图的独立顺序合同，不从待测的布局目录派生。
const ITEMS: [&str; 14] = [
    "quick-jump",
    "ai-assistant",
    "file-trays",
    "share",
    "tasks",
    "plugins",
    "terminal",
    "tags",
    "sort",
    "preview",
    "hidden-files",
    "new-tab",
    "refresh",
    "more",
];

fn press_setting(handle: AnyWindowHandle, id: &str, cx: &mut AsyncApp) -> Result<()> {
    category_settings::reveal_setting(handle, 2, id.to_owned(), cx)?;
    click(handle, id.to_owned(), cx)
}

fn check_order(handle: AnyWindowHandle, expected: &[&str], cx: &mut AsyncApp) -> Result<()> {
    let mut previous: Option<Bounds<Pixels>> = None;
    for id in ITEMS {
        let present = plugin_rows::present(handle, &format!("toolbar-item-{id}"), cx)?;
        ensure!(
            present == expected.contains(&id),
            "toolbar visibility mismatch: {id}"
        );
    }
    for id in expected {
        let current = settings_controls::bounds(handle, format!("toolbar-item-{id}"))?;
        let toolbar = settings_controls::bounds(handle, "file-toolbar")?;
        ensure!(
            current.left() >= toolbar.left()
                && current.right() <= toolbar.right()
                && current.top() >= toolbar.top()
                && current.bottom() <= toolbar.bottom(),
            "toolbar entry is clipped: {id}: {current:?} / {toolbar:?}"
        );
        if let Some(previous) = previous {
            ensure!(
                current.top() > previous.top() || current.left() >= previous.right() - px(1.),
                "toolbar order/overlap: {id}: {previous:?} -> {current:?}"
            );
        }
        previous = Some(current);
    }
    Ok(())
}

async fn settings(handle: AnyWindowHandle, cx: &mut AsyncApp) -> Result<()> {
    click(handle, "settings", cx)?;
    click(handle, ("settings-section", 2usize), cx)?;
    Ok(())
}

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "toolbar fixture", |this| {
        this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    handle.update(cx, |_, window, _| window.resize(size(px(1200.), px(800.))))?;
    settings(handle, cx).await?;
    press_setting(handle, "toolbar-layout-reset", cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    click(handle, "settings-back-to-files", cx)?;
    check_order(handle, &ITEMS, cx)?;
    completed.push("default-toolbar-matches-all-fourteen-screenshot-entries");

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
    wait(second, &other, cx, "second toolbar window", |this| {
        this.tab().pane().loading == LoadState::Ready
    })
    .await?;

    settings(handle, cx).await?;
    for _ in 0..12 {
        press_setting(handle, "toolbar-up-refresh", cx)?;
        settings_controls::saved(handle, entity, cx).await?;
    }
    press_setting(handle, "toolbar-visible-ai-assistant", cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    click(handle, "settings-back-to-files", cx)?;
    let mut reordered = vec!["refresh"];
    reordered.extend(
        ITEMS
            .into_iter()
            .filter(|id| !["refresh", "ai-assistant"].contains(id)),
    );
    check_order(handle, &reordered, cx)?;
    click(handle, "quick-jump", cx)?;
    ensure!(inspect(handle, entity, cx, |this, _, _| this.dialog
        == Some(Dialog::QuickJump))?);
    key(handle, "escape", cx)?;
    completed.push("settings-reorder-and-hide-real-toolbar-with-original-actions");

    let expected_layout = inspect(handle, entity, cx, |this, _, _| {
        this.settings.values["toolbarLayout"].clone()
    })?;
    wait(second, &other, cx, "toolbar settings broadcast", |this| {
        this.settings.values["toolbarLayout"] == expected_layout
    })
    .await?;
    check_order(second, &reordered, cx)?;
    let stale = inspect(second, &other, cx, |this, _, _| this.settings.clone())?;
    other.update(cx, |this, _| this.settings_saving = true);
    settings(handle, cx).await?;
    press_setting(handle, "toolbar-visible-share", cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    wait(
        second,
        &other,
        cx,
        "toolbar broadcast waits for active edit",
        |this| this.ai_settings.pending.is_some(),
    )
    .await?;
    ensure!(inspect(second, &other, cx, |this, _, _| this
        .settings
        .revision
        == stale.revision)?);
    let conflict = services
        .store
        .save_settings(&stale, stale.revision)
        .map_err(crate::i18n::display_error);
    ensure!(
        conflict.is_err(),
        "stale window overwrote newer toolbar settings"
    );
    other.update(cx, |this, cx| this.finish_settings_save(conflict, cx));
    let deferred = inspect(handle, entity, cx, |this, _, _| {
        this.settings.values["toolbarLayout"].clone()
    })?;
    ensure!(inspect(second, &other, cx, |this, _, _| this
        .settings
        .values["toolbarLayout"]
        == deferred)?);
    press_setting(handle, "toolbar-visible-share", cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    click(handle, "settings-back-to-files", cx)?;
    wait(
        second,
        &other,
        cx,
        "toolbar broadcast after deferred save",
        |this| this.settings.values["toolbarLayout"] == expected_layout,
    )
    .await?;
    let directory = inspect(handle, entity, cx, |this, _, _| this.local_directory())?
        .context("toolbar fixture directory")?;
    std::fs::write(
        directory.join(".toolbar-hidden"),
        "hidden-file broadcast fixture",
    )?;
    click(handle, "hidden-toggle", cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    wait(
        second,
        &other,
        cx,
        "manual settings refresh hidden entries",
        |this| {
            this.settings.bool("showHiddenFiles")
                && this.tab().pane().loading == LoadState::Ready
                && this
                    .tab()
                    .pane()
                    .entries
                    .iter()
                    .any(|entry| entry.display_name == ".toolbar-hidden")
        },
    )
    .await?;
    click(handle, "hidden-toggle", cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    wait(
        second,
        &other,
        cx,
        "manual settings restore hidden filter",
        |this| {
            !this.settings.bool("showHiddenFiles")
                && this.tab().pane().loading == LoadState::Ready
                && !this
                    .tab()
                    .pane()
                    .entries
                    .iter()
                    .any(|entry| entry.display_name == ".toolbar-hidden")
        },
    )
    .await?;
    second.update(cx, |_, window, _| window.remove_window())?;
    drop(other);
    completed.push("existing-second-window-receives-toolbar-layout-through-settings-broadcast");
    completed.push("in-flight-edit-defers-toolbar-snapshot-and-stale-save-cannot-overwrite-it");
    completed.push("manual-settings-broadcast-reloads-hidden-file-filter-in-existing-window");

    for (width, height, mode) in [(1200., 800., "light"), (900., 650., "dark")] {
        handle.update(cx, |_, window, cx| {
            window.resize(size(px(width), px(height)));
            entity.update(cx, |this, cx| this.set_setting("mode", json!(mode), cx));
        })?;
        settings_controls::saved(handle, entity, cx).await?;
        check_order(handle, &reordered, cx)?;
        polish::capture(handle, &format!("toolbar-layout-{mode}"), cx)?;
    }
    completed.push("configured-toolbar-fits-wide-light-and-narrow-dark");

    entity.update(cx, |this, cx| this.set_setting("fontSize", json!(20), cx));
    settings_controls::saved(handle, entity, cx).await?;
    check_order(handle, &reordered, cx)?;
    polish::capture(handle, "toolbar-layout-large-type", cx)?;
    entity.update(cx, |this, cx| this.set_setting("fontSize", json!(14), cx));
    settings_controls::saved(handle, entity, cx).await?;
    completed.push("large-type-keeps-every-visible-entry-within-toolbar-bounds");

    settings(handle, cx).await?;
    press_setting(handle, "toolbar-visible-ai-assistant", cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    click(handle, "settings-back-to-files", cx)?;
    let mut all_reordered = vec!["refresh"];
    all_reordered.extend(ITEMS.into_iter().filter(|id| *id != "refresh"));
    check_order(handle, &all_reordered, cx)?;
    completed.push("showing-an-entry-preserves-its-saved-position");

    settings(handle, cx).await?;
    for id in ITEMS {
        press_setting(handle, &format!("toolbar-visible-{id}"), cx)?;
        settings_controls::saved(handle, entity, cx).await?;
    }
    polish::capture(handle, "toolbar-settings-all-hidden", cx)?;
    click(handle, "settings-back-to-files", cx)?;
    check_order(handle, &[], cx)?;
    ensure!(
        !plugin_rows::present(handle, "toolbar-actions", cx)?,
        "empty action group occupies space"
    );
    key(handle, "cmd-k", cx)?;
    ensure!(inspect(handle, entity, cx, |this, _, _| this.dialog
        == Some(Dialog::QuickJump))?);
    key(handle, "escape", cx)?;
    settings(handle, cx).await?;
    press_setting(handle, "toolbar-layout-reset", cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    click(handle, "settings-back-to-files", cx)?;
    check_order(handle, &ITEMS, cx)?;
    completed.push("all-hidden-removes-empty-group-and-retains-settings-and-keyboard-recovery");

    settings(handle, cx).await?;
    press_setting(handle, "toolbar-up-ai-assistant", cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    press_setting(handle, "toolbar-down-ai-assistant", cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    press_setting(handle, "toolbar-up-ai-assistant", cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    press_setting(handle, "toolbar-visible-quick-jump", cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    category_settings::reveal_setting(handle, 2, "settings-toolbar-layout", cx)?;
    polish::capture(handle, "toolbar-settings", cx)?;
    completed.push("up-down-controls-save-layout-for-independent-restart");
    Ok(())
}

pub(super) async fn reload(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "toolbar reload", |this| {
        this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    let expected: Vec<_> = ITEMS.into_iter().filter(|id| *id != "quick-jump").collect();
    check_order(handle, &expected, cx)?;
    let value = inspect(handle, entity, cx, |this, _, _| {
        this.settings.values["toolbarLayout"].clone()
    })?;
    ensure!(value["order"][0] == "ai-assistant" && value["hidden"] == json!(["quick-jump"]));
    key(handle, "cmd-k", cx)?;
    ensure!(inspect(handle, entity, cx, |this, _, _| this.dialog
        == Some(Dialog::QuickJump))?);
    key(handle, "escape", cx)?;
    completed.push("separate-process-restores-order-and-hidden-state-with-shortcut-working");
    Ok(())
}
