//! 用真实输入和布局检查设置搜索，不把目录匹配当成跳转完成。
use super::*;

async fn query(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    value: &str,
    cx: &mut AsyncApp,
) -> Result<()> {
    click(handle, "settings-search", cx)?;
    let deadline = Instant::now() + Duration::from_secs(6);
    loop {
        let (focused, recording) = inspect(handle, entity, cx, |this, window, cx| {
            (
                this.form["settings-search"]
                    .focus_handle(cx)
                    .is_focused(window),
                this.shortcut_edit,
            )
        })?;
        if focused && recording.is_none() {
            break;
        }
        ensure!(
            Instant::now() < deadline,
            "search click did not focus the input and leave shortcut recording: focused={focused}, recording={recording:?}"
        );
        cx.background_executor()
            .timer(Duration::from_millis(40))
            .await;
        draw(handle, cx)?;
    }
    key(handle, "cmd-a", cx)?;
    text(handle, value, cx)?;
    wait(handle, entity, cx, "settings query received", |this| {
        this.settings_search.query == value
    })
    .await?;
    polish::frames(handle, cx, 4).await
}

async fn jump(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    value: &str,
    key: &'static str,
    target: &'static str,
    section: usize,
    cx: &mut AsyncApp,
) -> Result<()> {
    let before = inspect(handle, entity, cx, |this, _, _| {
        (this.settings.revision, this.settings.values.clone())
    })?;
    query(handle, entity, value, cx).await?;
    click(handle, format!("settings-search-hit-{key}"), cx)?;
    // 跳转会在 on_next_frame 更新滚动位置。后台窗口没有原生帧循环，先完成重排再读高亮。
    polish::frames(handle, cx, 3).await?;
    let painted = wait(handle, entity, cx, "settings jump painted", |this| {
        this.settings_section == section
            && this.settings_search.highlighted == Some(target)
            && this.settings_search.pending.get().is_none()
    })
    .await;
    if let Err(error) = painted {
        polish::capture(handle, "settings-search-failed-jump", cx)?;
        let state = inspect(handle, entity, cx, |this, _, _| {
            (
                this.settings_section,
                this.settings_search.query.clone(),
                this.settings_search.highlighted,
                this.settings_search.pending.get(),
            )
        })?;
        let bounds = theme_menus::bounds(handle, format!("settings-target-{target}"));
        let viewport = super::super::SETTINGS_SCROLLS.with(|all| {
            all.borrow()
                .get(&(handle.window_id(), section))
                .map(|scroll| (scroll.bounds(), scroll.offset()))
        });
        anyhow::bail!(
            "{error}; key={key}, state={state:?}, target={bounds:?}, viewport={viewport:?}"
        );
    }
    polish::frames(handle, cx, 28).await?;
    let bounds = theme_menus::bounds(handle, format!("settings-target-{target}"))?;
    let viewport = super::super::SETTINGS_SCROLLS
        .with(|all| all.borrow()[&(handle.window_id(), section)].bounds());
    ensure!(
        bounds.top() >= viewport.top() && bounds.top() < viewport.bottom() - px(30.),
        "jump target {target} is outside the content viewport: {bounds:?} / {viewport:?}"
    );
    ensure!(
        inspect(handle, entity, cx, |this, _, _| (
            this.settings.revision,
            this.settings.values.clone()
        ))? == before,
        "search or jump wrote settings"
    );
    Ok(())
}

async fn from_files(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let before = inspect(handle, entity, cx, |this, _, _| {
        (this.settings.revision, this.settings.values.clone())
    })?;
    key(handle, "cmd-f", cx)?;
    polish::frames(handle, cx, 4).await?;
    text(handle, "destination", cx)?;
    key(handle, "cmd-a", cx)?;
    for ch in ["s", ":"] {
        text(handle, ch, cx)?;
    }
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.dialog.is_none()
            && this.tab().browser().query == "s:")?,
        "partial prefix must filter files"
    );
    text(handle, ":", cx)?;
    polish::frames(handle, cx, 4).await?;
    key(handle, "enter", cx)?;
    text(handle, "no-setting-by-this-name-923", cx)?;
    key(handle, "enter", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.dialog
            == Some(Dialog::QuickJump)
            && this.quick_jump.query == "s::no-setting-by-this-name-923"
            && this.page == Page::Files)?,
        "empty or unmatched query navigated or lost focus"
    );
    key(handle, "escape", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, cx| this.dialog.is_none()
            && this.tab().browser().query == "destination"
            && this.search_input.read(cx).value().as_ref() == "destination")?,
        "Escape lost the original filter"
    );

    key(handle, "cmd-f", cx)?;
    key(handle, "cmd-a", cx)?;
    text(handle, "s：：壁纸 模糊", cx)?;
    polish::frames(handle, cx, 6).await?;
    click(handle, "quick-setting-wallpaperBlur", cx)?;
    polish::frames(handle, cx, 6).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.page == Page::Settings
            && this.settings_search.highlighted == Some("wallpaperBlur")
            && this.settings_search.pending.get().is_none())?,
        "full-width prefix missed visible wallpaper control"
    );
    click(handle, "settings-back-to-files", cx)?;
    key(handle, "cmd-k", cx)?;
    polish::frames(handle, cx, 5).await?;
    text(handle, "set:wallpaper", cx)?;
    key(handle, "down", cx)?;
    polish::frames(handle, cx, 6).await?;
    polish::capture(handle, "quick-setting-keyboard", cx)?;
    key(handle, "enter", cx)?;
    polish::frames(handle, cx, 6).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.page == Page::Settings
            && this.settings_search.highlighted == Some("wallpaperBlur")
            && this.tab().browser().query == "destination"
            && (this.settings.revision, this.settings.values.clone())
                == before)?,
        "keyboard jump changed settings, filter or selection"
    );
    click(handle, "settings-back-to-files", cx)?;
    key(handle, "cmd-f", cx)?;
    key(handle, "cmd-a", cx)?;
    text(handle, "s::", cx)?;
    polish::frames(handle, cx, 4).await?;
    text(handle, "壁纸", cx)?;
    polish::frames(handle, cx, 4).await?;
    polish::capture(handle, "quick-setting-wallpaper", cx)?;
    key(handle, "cmd-a", cx)?;
    text(handle, "s::恢复误删", cx)?;
    key(handle, "enter", cx)?;
    polish::frames(handle, cx, 10).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.settings_section == 7
            && this.settings_search.highlighted == Some("恢复误删的文件")
            && this.settings_search.pending.get().is_none())?,
        "guide did not reveal the matching entry"
    );
    polish::capture(handle, "quick-setting-recovery-guide", cx)?;
    click(handle, "settings-back-to-files", cx)?;
    Ok(())
}

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    entity.update(cx, |this, cx| this.set_setting("mode", "light".into(), cx));
    settings_controls::saved(handle, entity, cx).await?;
    handle.update(cx, |_, window, _| window.resize(size(px(1200.), px(800.))))?;
    from_files(handle, entity, cx).await?;
    completed
        .push("directory-and-quick-jump-prefixes-preserve-filters-and-reveal-settings-and-guide");
    click(handle, "settings", cx)?;
    polish::frames(handle, cx, 10).await?;
    let search = theme_menus::bounds(handle, "settings-search")?;
    let nav = theme_menus::bounds(handle, "settings-navigation")?;
    ensure!(
        search.size.width > px(140.) && search.bottom() <= nav.top() && search.right() < px(220.),
        "settings search is not in the sidebar under its heading: {search:?}/{nav:?}"
    );
    polish::capture(handle, "settings-search-empty-wide", cx)?;
    completed.push("settings-search-sits-under-the-sidebar-heading");

    query(handle, entity, "壁纸", cx).await?;
    polish::capture(handle, "settings-search-wallpaper-results", cx)?;
    jump(
        handle,
        entity,
        "壁纸 模糊",
        "wallpaperBlur",
        "wallpaperBlur",
        0,
        cx,
    )
    .await?;
    polish::capture(handle, "settings-search-wallpaper-jump", cx)?;
    completed.push("real-chinese-query-jumps-to-wallpaper-without-saving");

    jump(
        handle,
        entity,
        "面板背景",
        "colorPanelBg",
        "colorPanelBg",
        0,
        cx,
    )
    .await?;
    let editor = theme_menus::bounds(handle, "settings-target-colorPanelBg")?;
    ensure!(
        editor.size.height > px(150.),
        "advanced color editor was not expanded: {editor:?}"
    );
    polish::capture(handle, "settings-search-color-jump", cx)?;
    completed.push("hidden-color-search-expands-advanced-colors-and-the-real-editor");

    jump(
        handle,
        entity,
        "显示隐藏文件",
        "showHiddenFiles",
        "showHiddenFiles",
        1,
        cx,
    )
    .await?;
    completed.push("search-jumps-across-categories-without-changing-the-option");
    let copy = aether_core::settings::shortcuts::SHORTCUTS
        .iter()
        .find(|command| command.id == "copy")
        .context("copy shortcut")?;
    jump(handle, entity, "复制", copy.id, copy.id, 2, cx).await?;
    completed.push("shortcut-search-locates-the-specific-key-binding");

    let copy_index = aether_core::settings::shortcuts::SHORTCUTS
        .iter()
        .position(|command| command.id == copy.id)
        .context("copy shortcut index")?;
    click(handle, ("shortcut-key", copy_index), cx)?;
    ensure!(inspect(handle, entity, cx, |this, _, _| this
        .shortcut_edit
        == Some(copy.id))?);
    let before_recording_search = inspect(handle, entity, cx, |this, _, _| {
        (this.settings.revision, this.settings.values.clone())
    })?;
    query(handle, entity, "wallpaper", cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            this.shortcut_edit.is_none()
                && this.shortcut_error.is_none()
                && (this.settings.revision, this.settings.values.clone()) == before_recording_search
        })?,
        "focusing search did not cancel shortcut recording without saving"
    );
    completed.push("search-focus-cancels-shortcut-recording-without-saving-a-binding");
    key(handle, "down", cx)?;
    ensure!(inspect(handle, entity, cx, |this, _, _| this
        .settings_search
        .selected
        == 1)?);
    key(handle, "enter", cx)?;
    wait(handle, entity, cx, "keyboard setting jump", |this| {
        this.settings_section == 0
            && this.settings_search.highlighted == Some("wallpaperBlur")
            && !this.settings_search.active()
    })
    .await?;
    completed.push("down-and-enter-select-and-jump-to-a-search-result");

    query(handle, entity, "快捷键", cx).await?;
    let section = inspect(handle, entity, cx, |this, _, _| this.settings_section)?;
    let results_scroll = super::super::SETTINGS_SCROLLS
        .with(|all| all.borrow()[&(handle.window_id(), section)].clone());
    key(handle, "up", cx)?;
    polish::frames(handle, cx, 6).await?;
    ensure!(
        results_scroll.offset().y < px(-200.)
            && inspect(handle, entity, cx, |this, _, _| this
                .settings_search
                .selected
                > 1)?,
        "Up did not wrap and reveal the last search result"
    );
    key(handle, "down", cx)?;
    polish::frames(handle, cx, 6).await?;
    let first_result = theme_menus::bounds(handle, "settings-search-hit-help")?;
    ensure!(
        first_result.top() >= results_scroll.bounds().top()
            && first_result.bottom() <= results_scroll.bounds().bottom()
            && inspect(handle, entity, cx, |this, _, _| this
                .settings_search
                .selected
                == 0)?,
        "Down did not wrap back to a visible first result: {first_result:?}"
    );
    zoom::scroll(
        handle,
        results_scroll.bounds().center(),
        ScrollDelta::Pixels(point(px(0.), px(-420.))),
        false,
        cx,
    )?;
    polish::frames(handle, cx, 6).await?;
    ensure!(
        results_scroll.offset().y < px(-200.),
        "manual result scrolling snapped back to the selected result: {:?}",
        results_scroll.offset()
    );
    query(handle, entity, "wallpaper", cx).await?;
    ensure!(
        results_scroll.offset().y == px(0.),
        "a changed query kept the old result scroll offset"
    );
    completed.push("manual-results-scroll-remains-free-and-new-queries-start-at-the-top");

    query(handle, entity, "no-such-setting-98236", cx).await?;
    draw(handle, cx)?;
    let _ = theme_menus::bounds(handle, "settings-search-empty")?;
    key(handle, "enter", cx)?;
    ensure!(inspect(handle, entity, cx, |this, _, _| this
        .settings_section
        == 0
        && this.error.is_none())?);
    key(handle, "escape", cx)?;
    polish::frames(handle, cx, 4).await?;
    ensure!(inspect(handle, entity, cx, |this, _, _| this
        .settings_search
        .query
        .is_empty())?);
    completed.push("empty-results-and-escape-preserve-the-current-settings");

    jump(handle, entity, "折射", "plugins", "plugins", 8, cx).await?;
    completed.push("uninstalled-material-search-links-to-plugins");

    jump(
        handle,
        entity,
        "访达经典",
        "pluginDiscovery",
        "pluginDiscovery",
        8,
        cx,
    )
    .await?;
    ensure!(entity.read_with(cx, |this, _| this.plugin_editor.category
        == crate::views::plugins::PluginCategory::Discover));
    completed.push("finder-classic-reveals-discovery-without-installing");

    plugin_platform::press(handle, "plugin-category:mine", cx)?;
    jump(handle, entity, "图标", "fileIcons", "fileIcons", 0, cx).await?;
    jump(
        handle,
        entity,
        "图标插件",
        "iconPlugins",
        "iconPlugins",
        8,
        cx,
    )
    .await?;
    ensure!(inspect(handle, entity, cx, |this, _, _| {
        this.plugin_editor.category == crate::views::plugins::PluginCategory::Official
    })?);
    completed.push("icon-search-reveals-official-packages-from-the-empty-local-category");

    entity.update(cx, |this, cx| this.set_setting("mode", "dark".into(), cx));
    settings_controls::saved(handle, entity, cx).await?;
    handle.update(cx, |_, window, _| window.resize(size(px(900.), px(600.))))?;
    key(handle, "cmd-f", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, window, cx| {
            this.page == Page::Settings
                && this.form["settings-search"]
                    .focus_handle(cx)
                    .is_focused(window)
        })?,
        "Cmd-F escaped settings search"
    );
    query(handle, entity, "FONT SIZE", cx).await?;
    polish::capture(handle, "settings-search-dark-narrow-results", cx)?;
    jump(handle, entity, "FONT SIZE", "fontSize", "fontSize", 0, cx).await?;
    polish::capture(handle, "settings-search-dark-narrow-jump", cx)?;
    completed.push("narrow-dark-search-and-cmd-f-remain-inside-settings");
    wait(handle, entity, cx, "search highlight expired", |this| {
        this.settings_search.highlighted.is_none()
    })
    .await?;
    completed.push("destination-highlight-expires-after-navigation");

    entity.update(cx, |this, cx| -> Result<()> {
        use aether_core::{
            material_plugins::{MaterialPackage, MaterialRegistry},
            theme_plugins::ThemeRegistry,
        };
        let mut materials = MaterialRegistry::default();
        materials.install(
            MaterialPackage::parse(include_bytes!(
                "../../../../../plugins/materials/wallpaper-refraction.json"
            ))?,
            true,
        )?;
        let mut themes = ThemeRegistry::default();
        themes.install(theme_menus::package(), true)?;
        this.set_setting("materialPlugins", serde_json::to_value(materials)?, cx);
        this.set_setting("themePlugins", serde_json::to_value(themes)?, cx);
        this.set_setting("showMorePalettes", true.into(), cx);
        this.set_setting("liquidGlassSource", "wallpaper".into(), cx);
        this.set_setting("mediaGridLinked", false.into(), cx);
        Ok(())
    })?;
    settings_controls::saved(handle, entity, cx).await?;
    let targets = inspect(handle, entity, cx, |this, _, _| {
        crate::views::settings::rendered_search_targets(&this.settings, &this.assets.materials)
    })?;
    ensure!(targets.len() > 100, "catalog traversal missed settings");
    for &(key, target, section) in &targets {
        jump(handle, entity, key, key, target, section, cx)
            .await
            .with_context(|| format!("catalog destination {key}"))?;
    }
    eprintln!("AETHER_SETTINGS_SEARCH_TARGETS {}", targets.len());
    completed.push("every-available-catalog-result-reaches-its-visible-production-anchor");
    Ok(())
}
