use super::*;
use aether_core::material_plugins::MaterialPackage;
use gpui_kit::test::{TestQueryExt as _, TestWindowExt as _};
use std::time::{Duration, Instant};

#[cfg(feature = "toolbar-glass")]
mod backdrop;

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

pub(super) async fn show_all(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<()> {
    entity.update(cx, |this, cx| {
        this.set_setting("toolbarLayout", json!({"order":[], "hidden":[]}), cx)
    });
    settings_controls::saved(handle, entity, cx).await?;
    polish::frames(handle, cx, 4).await
}

pub(super) async fn resize_to(
    handle: AnyWindowHandle,
    width: f32,
    height: f32,
    cx: &mut AsyncApp,
) -> Result<()> {
    let expected = size(px(width), px(height));
    handle.update(cx, |_, window, _| window.resize(expected))?;
    let deadline = Instant::now() + Duration::from_secs(3);
    loop {
        polish::frames(handle, cx, 1).await?;
        let viewport = handle.update(cx, |_, window, _| window.viewport_size())?;
        if viewport == expected {
            polish::frames(handle, cx, 2).await?;
            let settled = handle.update(cx, |_, window, _| window.viewport_size())?;
            ensure!(
                settled == expected,
                "window viewport changed while settling: expected {expected:?}, got {settled:?}"
            );
            return Ok(());
        }
        ensure!(
            Instant::now() < deadline,
            "window resize did not settle: expected {expected:?}, got {viewport:?}"
        );
    }
}

fn press_setting(handle: AnyWindowHandle, id: &str, cx: &mut AsyncApp) -> Result<()> {
    category_settings::reveal_setting(handle, 2, id.to_owned(), cx)?;
    click(handle, id.to_owned(), cx)
}

fn drag_setting(
    handle: AnyWindowHandle,
    source: &str,
    target: &str,
    cx: &mut AsyncApp,
) -> Result<()> {
    draw(handle, cx)?;
    let source_row = format!("toolbar-setting-{source}");
    let target_row = format!("toolbar-setting-{target}");
    let from = settings_controls::bounds(handle, source_row.clone())?;
    let to = settings_controls::bounds(handle, target_row.clone())?;
    let first_row = if from.top() < to.top() {
        source_row
    } else {
        target_row.clone()
    };
    category_settings::reveal_setting(handle, 2, first_row, cx)?;
    settings_navigation_reorder::drag(handle, &format!("toolbar-drag-{source}"), &target_row, cx)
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
    let toolbar = settings_controls::bounds(handle, "file-toolbar")?;
    let group = settings_controls::bounds(handle, "view-switcher")?;
    let dual = settings_controls::bounds(handle, "dual-layout")?;
    let picker = settings_controls::bounds(handle, "pane-layout-trigger")?;
    let address = settings_controls::bounds(handle, "address-bar")?;
    let copy = settings_controls::bounds(handle, "copy-current-path")?;
    let favorite = settings_controls::bounds(handle, "favorite-current-path")?;
    let edit = settings_controls::bounds(handle, "edit-path")?;
    let search = settings_controls::bounds(handle, "directory-search")?;
    let history = settings_controls::bounds(handle, "navigation-history")?;
    ensure!(
        history.left() >= toolbar.left()
            && history.right() <= search.left()
            && address.left() >= toolbar.left()
            && address.right() <= toolbar.right()
            && copy.left() >= address.left()
            && copy.right() <= favorite.left()
            && favorite.right() + px(48.) <= edit.left()
            && edit.right() <= address.right()
            && ((history.right() <= address.left() && address.right() <= search.left())
                || edit.bottom() <= history.top().min(search.top()))
            && search.left() >= toolbar.left()
            && search.right() <= toolbar.right()
            && search.bottom() <= group.top()
            && search.size.width >= px(160.),
        "navigation clipped or overlapping: {history:?}, {address:?}, {copy:?}, {favorite:?}, {edit:?}, {search:?}, {toolbar:?}"
    );
    ensure!(
        toolbar.left() <= group.left()
            && group.right() < dual.left()
            && dual.right() <= picker.left()
            && picker.right() <= toolbar.right()
            && picker.top() <= dual.center().y
            && dual.center().y <= picker.bottom()
            && group.top() >= toolbar.top()
            && group.bottom() <= toolbar.bottom()
            && group.top() <= dual.center().y
            && group.bottom() >= dual.center().y,
        "view group or layout control escaped the directory row: {group:?}, {dual:?}, {picker:?}, {toolbar:?}"
    );
    let mut edge = group.left();
    for index in 0usize..3 {
        let item = settings_controls::bounds(handle, ("view", index))?;
        ensure!(
            item.left() >= edge - px(1.)
                && item.right() <= group.right()
                && item.top() >= group.top()
                && item.bottom() <= group.bottom()
                && item.size.width >= px(24.)
                && item.size.height >= px(24.),
            "view target {index} overlaps or is clipped: {item:?}, {group:?}"
        );
        edge = item.right();
    }
    for id in expected {
        let current = settings_controls::bounds(handle, format!("toolbar-item-{id}"))?;
        ensure!(
            current.left() >= toolbar.left()
                && current.right() <= toolbar.right()
                && current.top() >= toolbar.top()
                && current.bottom() <= toolbar.bottom()
                && (current.right() <= group.left() || current.top() >= group.bottom()),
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

fn check_view(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    expected: ViewMode,
    focused: bool,
    cx: &mut AsyncApp,
) -> Result<()> {
    handle.update(cx, |_, window, cx| -> Result<()> {
        window.render_frame(cx);
        ensure!(
            entity.read(cx).tab().mode() == expected,
            "expected {expected:?}"
        );
        let scope = ElementId::from("view-switcher");
        let options: Vec<_> = window
            .find_all_by_role(Role::RadioButton)
            .into_iter()
            .filter(|option| option.path().contains(&scope))
            .collect();
        ensure!(options.len() == 3, "missing view radios: {options:?}");
        for (index, mode) in [ViewMode::List, ViewMode::Grid, ViewMode::Columns]
            .into_iter()
            .enumerate()
        {
            let id = ElementId::from(("view", index));
            let option = options
                .iter()
                .find(|item| item.path().contains(&id))
                .with_context(|| format!("missing view option {mode:?}"))?;
            ensure!(
                option.label().is_some_and(|label| !label.is_empty())
                    && option.checked() == Some(mode == expected)
                    && option.selected() == Some(mode == expected)
                    && option.focused() == Some(focused && mode == expected),
                "view selection or focus does not follow {expected:?}: {option:?}"
            );
        }
        Ok(())
    })?
}

// 单选语义正确不代表用户能看出选中了哪一项。取图标上方的胶囊底色，避开字形和焦点环。
fn check_indicator(handle: AnyWindowHandle, selected: usize, cx: &mut AsyncApp) -> Result<()> {
    let mut samples = [0u8; 3];
    handle.update(cx, |_, window, cx| -> Result<()> {
        window.draw(cx).clear(cx);
        let image = window.render_to_image()?;
        let scale = window.scale_factor();
        for (index, sample) in samples.iter_mut().enumerate() {
            let bounds = settings_controls::bounds(handle, ("view", index))?;
            let x = f32::from(bounds.center().x);
            let y = f32::from(bounds.top() + bounds.size.height * 0.13);
            let [r, g, b, _] = image.get_pixel((x * scale) as u32, (y * scale) as u32).0;
            *sample = ((u16::from(r) + u16::from(g) + u16::from(b)) / 3) as u8;
        }
        ensure!(
            samples
                .iter()
                .enumerate()
                .all(|(i, value)| { i == selected || value.abs_diff(samples[selected]) >= 64 }),
            "view {selected} is indistinguishable from its neighbors: {samples:?}"
        );
        Ok(())
    })?
}

pub(super) async fn view_selection(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "view selection fixture", |this| {
        this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    resize_to(handle, 1200., 800., cx).await?;
    install_glass(entity, cx);
    settings_controls::saved(handle, entity, cx).await?;
    for mode in ["light", "dark"] {
        entity.update(cx, |this, cx| this.set_setting("mode", json!(mode), cx));
        settings_controls::saved(handle, entity, cx).await?;
        for (index, view) in [ViewMode::List, ViewMode::Grid, ViewMode::Columns]
            .into_iter()
            .enumerate()
        {
            click(handle, ("view", index), cx)?;
            theme_menus::move_pointer(handle, point(px(24.), px(20.)), cx).await?;
            check_view(handle, entity, view, true, cx)?;
            polish::capture(handle, &format!("view-{mode}-{index}"), cx)?;
            check_indicator(handle, index, cx)?;
        }
    }
    completed.push("list-grid-columns-have-distinct-selected-fills-in-light-and-dark");
    view_switcher(handle, entity, cx).await?;
    completed.push("view-radios-share-one-tab-stop-wrap-and-only-change-the-active-pane");
    Ok(())
}

async fn view_switcher(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<()> {
    for _ in 0..2 {
        click(handle, ("view", 1usize), cx)?;
        check_view(handle, entity, ViewMode::Grid, true, cx)?;
    }
    key(handle, "tab", cx)?;
    check_view(handle, entity, ViewMode::Grid, false, cx)?;
    key(handle, "shift-tab", cx)?;
    check_view(handle, entity, ViewMode::Grid, true, cx)?;
    for (stroke, mode) in [
        ("right", ViewMode::Columns),
        ("right", ViewMode::List),
        ("left", ViewMode::Columns),
        ("home", ViewMode::List),
        ("down", ViewMode::Grid),
        ("up", ViewMode::List),
        ("end", ViewMode::Columns),
    ] {
        key(handle, stroke, cx)?;
        check_view(handle, entity, mode, true, cx)?;
    }
    polish::frames(handle, cx, 24).await?;
    let indicator = settings_controls::bounds(handle, "view-indicator")?;
    let columns = settings_controls::bounds(handle, ("view", 2usize))?;
    ensure!(
        indicator.contains(&columns.center()),
        "selection missed Columns: {indicator:?}"
    );
    polish::capture(handle, "toolbar-view-keyboard", cx)?;
    click(handle, ("view", 0usize), cx)?;
    click(handle, "dual-layout", cx)?;
    wait(handle, entity, cx, "toolbar dual panes", |this| {
        this.tab().is_dual()
            && this
                .tab()
                .panes
                .iter()
                .all(|pane| pane.loading == LoadState::Ready)
    })
    .await?;
    click(handle, ("view", 1usize), cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            this.tab().is_dual()
                && this.tab().mode_for(0) == ViewMode::Grid
                && this.tab().mode_for(1) == ViewMode::List
        })?,
        "switching views changed the opposite pane"
    );
    theme_menus::move_pointer(handle, point(px(24.), px(20.)), cx).await?;
    polish::capture(handle, "view-dual-grid", cx)?;
    check_indicator(handle, 1, cx)?;
    click(handle, "dual-layout", cx)?;
    check_view(handle, entity, ViewMode::Grid, false, cx)?;
    click(handle, ("view", 0usize), cx)
}

async fn check_vertical_rail(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    expected: &[&str],
    capture: &str,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    // 只替换本窗的测试夹具，不把垂直布局写入共享设置。
    let mut layout = inspect(handle, entity, cx, |this, _, _| this.settings.clone())?;
    layout.set("verticalTabs", json!(true))?;
    layout.set("verticalTabsCollapsed", json!(false))?;
    layout.set("verticalTabsWidth", json!(300))?;
    let (original, vertical) = entity.update(cx, |this, cx| {
        // 与 set_setting 一样同步已解析皮肤的有效方向，避免只改设置却仍测到横向标签。
        let vertical =
            std::mem::replace(&mut this.appearance.vertical, layout.bool("verticalTabs"));
        cx.notify();
        (std::mem::replace(&mut this.settings, layout), vertical)
    });
    check_order(handle, expected, cx)?;
    ensure!(entity.read_with(cx, |this, _| this.vertical_tabs()));
    let actions = settings_controls::bounds(handle, "toolbar-actions")?;
    let group = settings_controls::bounds(handle, "view-switcher")?;
    ensure!(
        actions.top() >= group.bottom(),
        "vertical rail did not reflow actions"
    );
    polish::capture(handle, capture, cx)?;
    let files = inspect(handle, entity, cx, |this, _, _| {
        *this.pointer.viewport.borrow()
    })?;
    ensure!(
        files.size.height >= px(80.),
        "file viewport too short: {files:?}"
    );
    click(handle, "edit-path", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, window, cx| this.path_editing
            && this.path_input.focus_handle(cx).is_focused(window))?,
        "the vertical rail masked the path editor"
    );
    // 非激活窗口的直接事件派发没有原生 Blur，使用正常的退出编辑快捷键。
    let active = handle.update(cx, |_, window, _| window.is_window_active())?;
    if !active {
        key(handle, "escape", cx)?;
    }
    click(handle, "directory-search", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, window, cx| this
            .search_input
            .focus_handle(cx)
            .is_focused(window))?,
        "{capture}: search did not receive focus (active={active})"
    );
    ensure!(
        !inspect(handle, entity, cx, |this, _, _| this.path_editing)?,
        "{capture}: path editor stayed open (active={active})"
    );
    let transition = if active {
        "active-path-editor-blurs-on-search-click"
    } else {
        "inactive-direct-dispatch-exits-path-editor-with-escape-before-search"
    };
    if !completed.contains(&transition) {
        completed.push(transition);
    }
    text(handle, "alpha", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.tab().browser().query
            == "alpha")?,
        "{capture}: search query did not follow text input"
    );
    wait(handle, entity, cx, "filtered toolbar search", |this| {
        let pane = this.tab().pane();
        matches!(pane.projected.indices.as_slice(), [index] if pane.entries[*index].display_name == "alpha.txt")
    })
    .await?;
    click(handle, "clear-search", cx)?;
    wait(handle, entity, cx, "cleared toolbar search", |this| {
        this.tab().browser().query.is_empty() && this.tab().pane().projected.indices.len() == 5
    })
    .await?;
    entity.update(cx, |this, cx| {
        this.settings = original;
        this.appearance.vertical = vertical;
        cx.notify();
    });
    Ok(())
}

async fn settings(handle: AnyWindowHandle, cx: &mut AsyncApp) -> Result<()> {
    click(handle, "settings", cx)?;
    click(handle, ("settings-section", 2usize), cx)?;
    Ok(())
}

pub(super) async fn overflow_item(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    item: &str,
    cx: &mut AsyncApp,
) -> Result<()> {
    if !inspect(handle, entity, cx, |this, _, _| this.more_menu)? {
        click(handle, "more-actions", cx)?;
    }
    polish::frames(handle, cx, 24).await?;
    let id = format!("toolbar-overflow-{item}");
    for _ in 0..12 {
        draw(handle, cx)?;
        ensure!(
            inspect(handle, entity, cx, |this, _, _| this.more_menu)?,
            "More closed before activating {item}"
        );
        let viewport = handle.update(cx, |_, window, _| window.viewport_size())?;
        let target = theme_menus::bounds(handle, id.clone())?;
        if target.top() >= px(8.) && target.bottom() <= viewport.height - px(8.) {
            click(handle, id, cx)?;
            polish::frames(handle, cx, 16).await?;
            return Ok(());
        }
        let delta = if target.top() < px(8.) { 160. } else { -160. };
        zoom::scroll(
            handle,
            point(target.center().x, viewport.height / 2.),
            ScrollDelta::Pixels(point(px(0.), px(delta))),
            false,
            cx,
        )?;
        polish::frames(handle, cx, 8).await?;
    }
    anyhow::bail!("overflow item {item} remained clipped")
}

async fn overflow_actions(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    for (item, dialog) in [
        ("quick-jump", Dialog::QuickJump),
        ("file-trays", Dialog::FileTrays),
    ] {
        overflow_item(handle, entity, item, cx).await?;
        ensure!(inspect(handle, entity, cx, |this, _, _| this.dialog
            == Some(dialog)
            && !this.more_menu)?);
        key(handle, "escape", cx)?;
        polish::frames(handle, cx, 24).await?;
    }
    completed.push("hidden-quick-jump-and-file-trays-open-their-original-dialogs-from-more");

    overflow_item(handle, entity, "tasks", cx).await?;
    ensure!(inspect(handle, entity, cx, |this, _, _| this.task_panel_open)?);
    ensure!(plugin_rows::present(handle, "active-tasks-panel", cx)?);
    click(handle, "close-tasks", cx)?;
    polish::frames(handle, cx, 24).await?;
    if inspect(handle, entity, cx, |this, _, _| this.more_menu)? {
        key(handle, "escape", cx)?;
        polish::frames(handle, cx, 24).await?;
    }
    overflow_item(handle, entity, "sort", cx).await?;
    ensure!(inspect(handle, entity, cx, |this, _, _| this.sort_menu)?);
    key(handle, "home", cx)?;
    key(handle, "down", cx)?;
    key(handle, "down", cx)?;
    key(handle, "enter", cx)?;
    ensure!(inspect(handle, entity, cx, |this, _, _| this
        .tab()
        .browser()
        .sort
        == crate::state::projection::Sort::Size)?);
    polish::frames(handle, cx, 24).await?;
    if inspect(handle, entity, cx, |this, _, _| this.more_menu)? {
        key(handle, "escape", cx)?;
        polish::frames(handle, cx, 24).await?;
    }
    completed.push("hidden-task-panel-and-sort-options-remain-live-inside-more");

    overflow_item(handle, entity, "plugins", cx).await?;
    ensure!(inspect(handle, entity, cx, |this, _, _| this
        .plugin_workbench
        .commands_open
        && !this.more_menu)?);
    click(handle, "plugin-back", cx)?;
    polish::frames(handle, cx, 24).await?;
    let preview = inspect(handle, entity, cx, |this, _, _| this.show_preview)?;
    overflow_item(handle, entity, "preview", cx).await?;
    ensure!(inspect(handle, entity, cx, |this, _, _| this.show_preview
        != preview
        && !this.more_menu)?);
    overflow_item(handle, entity, "preview", cx).await?;
    ensure!(inspect(handle, entity, cx, |this, _, _| this.show_preview
        == preview)?);
    overflow_item(handle, entity, "hidden-files", cx).await?;
    settings_controls::saved(handle, entity, cx).await?;
    ensure!(inspect(handle, entity, cx, |this, _, _| this
        .settings
        .bool("showHiddenFiles"))?);
    overflow_item(handle, entity, "hidden-files", cx).await?;
    settings_controls::saved(handle, entity, cx).await?;
    ensure!(!inspect(handle, entity, cx, |this, _, _| this
        .settings
        .bool("showHiddenFiles"))?);
    completed
        .push("hidden-plugin-workbench-preview-and-hidden-files-keep-original-state-and-actions");

    let tabs = inspect(handle, entity, cx, |this, _, _| this.tabs.len())?;
    overflow_item(handle, entity, "new-tab", cx).await?;
    wait(handle, entity, cx, "new tab from overflow", |this| {
        this.tabs.len() == tabs + 1
    })
    .await?;
    completed.push("hidden-new-tab-action-retains-delayed-single-click-behavior");
    Ok(())
}

fn install_glass(entity: &Entity<Explorer>, cx: &mut AsyncApp) -> serde_json::Value {
    entity.update(cx, |this, cx| {
        let original = this.settings.values["materialPlugins"].clone();
        this.change_material_plugins(
            |registry| {
                let package = MaterialPackage::parse(include_bytes!(
                    "../../../../../plugins/materials/toolbar-glass.json"
                ))?;
                registry.install(package, true)
            },
            cx,
        );
        original
    })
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
    resize_to(handle, 1200., 800., cx).await?;
    check_order(
        handle,
        &[
            "quick-jump",
            "ai-assistant",
            "file-trays",
            "share",
            "tasks",
            "terminal",
            "sort",
            "preview",
            "refresh",
            "more",
        ],
        cx,
    )?;
    polish::capture(handle, "toolbar-essentials", cx)?;
    click(handle, "more-actions", cx)?;
    polish::frames(handle, cx, 20).await?;
    for id in ["plugins", "tags", "hidden-files", "new-tab"] {
        ensure!(
            plugin_rows::present(handle, &format!("toolbar-overflow-{id}"), cx)?,
            "{id} missing from More"
        );
    }
    key(handle, "escape", cx)?;
    polish::frames(handle, cx, 20).await?;
    settings(handle, cx).await?;
    press_setting(handle, "toolbar-layout-all", cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    click(handle, "settings-back-to-files", cx)?;
    check_order(handle, &ITEMS, cx)?;
    completed.push(
        "default shows ten tools and More exposes the other four; Show all restores fourteen",
    );
    let original = install_glass(entity, cx);
    settings_controls::saved(handle, entity, cx).await?;
    polish::frames(handle, cx, 8).await?;
    ensure!(inspect(handle, entity, cx, |this, _, _| {
        aether_core::material_plugins::MaterialRegistry::from_settings(&this.settings)
            .toolbar_style()
            .is_some()
    })?);
    check_order(handle, &ITEMS, cx)?;
    polish::capture(handle, "toolbar-glass-default", cx)?;
    #[cfg(feature = "toolbar-glass")]
    backdrop::verify(handle, entity, completed, cx).await?;
    view_switcher(handle, entity, cx).await?;
    completed.push("view-radios-share-one-tab-stop-wrap-and-only-change-the-active-pane");

    check_vertical_rail(
        handle,
        entity,
        &ITEMS,
        "toolbar-layout-vertical",
        completed,
        cx,
    )
    .await?;
    resize_to(handle, 900., 600., cx).await?;
    check_vertical_rail(
        handle,
        entity,
        &ITEMS,
        "toolbar-layout-vertical-narrow",
        completed,
        cx,
    )
    .await?;
    resize_to(handle, 1200., 800., cx).await?;
    completed.push("wide-vertical-tabs-keep-all-toolbar-controls-reachable");

    let (services, paths, location) = inspect(handle, entity, cx, |this, _, _| {
        (
            this.services.clone(),
            this.paths.clone(),
            this.tab().pane().location.clone(),
        )
    })?;
    let (second, other) = cx.update(|cx| {
        crate::app::create_window(services.clone(), paths.clone(), location, None, true, cx)
    })?;
    wait(second, &other, cx, "second toolbar window", |this| {
        this.tab().pane().loading == LoadState::Ready
    })
    .await?;

    settings(handle, cx).await?;
    for target in ITEMS[..12].iter().rev() {
        drag_setting(handle, "refresh", target, cx)?;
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
    let (fresh, view) = cx.update(|cx| {
        crate::app::create_window(
            services.clone(),
            paths,
            aether_core::Location::Local(directory.clone()),
            None,
            true,
            cx,
        )
    })?;
    wait(fresh, &view, cx, "new window first directory", |this| {
        this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    ensure!(
        inspect(fresh, &view, cx, |this, _, _| {
            let pane = this.tab().pane();
            this.settings.bool("showHiddenFiles")
                && pane
                    .entries
                    .iter()
                    .any(|entry| entry.display_name == ".toolbar-hidden")
        })?,
        "new window ignored the saved hidden-file preference until refresh"
    );
    fresh.update(cx, |_, window, _| window.remove_window())?;
    drop(view);
    completed.push("new-window-first-scan-respects-saved-hidden-files");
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
        resize_to(handle, width, height, cx).await?;
        entity.update(cx, |this, cx| this.set_setting("mode", json!(mode), cx));
        settings_controls::saved(handle, entity, cx).await?;
        check_order(handle, &reordered, cx)?;
        polish::capture(handle, &format!("toolbar-layout-{mode}"), cx)?;
    }
    completed.push("configured-toolbar-fits-wide-light-and-narrow-dark");

    settings(handle, cx).await?;
    press_setting(handle, "toolbar-visible-ai-assistant", cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    click(handle, "settings-back-to-files", cx)?;
    let mut all_reordered = vec!["refresh"];
    all_reordered.extend(ITEMS.into_iter().filter(|id| *id != "refresh"));
    check_order(handle, &all_reordered, cx)?;
    completed.push("showing-an-entry-preserves-its-saved-position");

    entity.update(cx, |this, cx| this.set_setting("fontSize", json!(20), cx));
    settings_controls::saved(handle, entity, cx).await?;
    check_order(handle, &all_reordered, cx)?;
    polish::capture(handle, "toolbar-layout-large-type", cx)?;
    resize_to(handle, 900., 600., cx).await?;
    check_vertical_rail(
        handle,
        entity,
        &all_reordered,
        "toolbar-layout-vertical-large-type",
        completed,
        cx,
    )
    .await?;
    completed.push("vertical-tabs-keep-path-editor-and-search-operable-at-minimum-size");
    resize_to(handle, 900., 650., cx).await?;
    entity.update(cx, |this, cx| this.set_setting("fontSize", json!(14), cx));
    settings_controls::saved(handle, entity, cx).await?;
    completed.push("large-type-keeps-every-visible-entry-within-toolbar-bounds");

    entity.update(cx, |this, cx| {
        this.set_setting("materialPlugins", original, cx)
    });
    settings_controls::saved(handle, entity, cx).await?;
    check_order(handle, &all_reordered, cx)?;

    settings(handle, cx).await?;
    ensure!(!plugin_rows::present(handle, "toolbar-visible-more", cx)?);
    ensure!(plugin_rows::present(
        handle,
        "toolbar-more-always-shown",
        cx
    )?);
    for id in ITEMS.into_iter().filter(|id| *id != "more") {
        press_setting(handle, &format!("toolbar-visible-{id}"), cx)?;
        settings_controls::saved(handle, entity, cx).await?;
    }
    polish::capture(handle, "toolbar-settings-all-hidden", cx)?;
    click(handle, "settings-back-to-files", cx)?;
    check_order(handle, &["more"], cx)?;
    ensure!(
        plugin_rows::present(handle, "toolbar-actions", cx)?,
        "More must remain reachable when every other tool is hidden"
    );
    click(handle, "more-actions", cx)?;
    polish::frames(handle, cx, 24).await?;
    for id in ITEMS.into_iter().filter(|id| *id != "more") {
        ensure!(
            plugin_rows::present(handle, &format!("toolbar-overflow-{id}"), cx)?,
            "{id} was not moved into More"
        );
    }
    polish::capture(handle, "toolbar-more-all-tools", cx)?;
    key(handle, "escape", cx)?;
    polish::frames(handle, cx, 24).await?;
    overflow_actions(handle, entity, completed, cx).await?;
    key(handle, "cmd-k", cx)?;
    ensure!(inspect(handle, entity, cx, |this, _, _| this.dialog
        == Some(Dialog::QuickJump))?);
    key(handle, "escape", cx)?;
    settings(handle, cx).await?;
    press_setting(handle, "toolbar-layout-reset", cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    ensure!(
        entity.read_with(cx, |this, _| this.settings.values["toolbarLayout"]
            == json!(aether_core::settings::toolbar::ToolbarLayout::essentials()))
    );
    press_setting(handle, "toolbar-layout-all", cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    click(handle, "settings-back-to-files", cx)?;
    check_order(handle, &ITEMS, cx)?;
    completed
        .push("all-hidden-keeps-more-with-every-tool-and-retains-settings-and-keyboard-recovery");

    settings(handle, cx).await?;
    drag_setting(handle, "ai-assistant", "quick-jump", cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    drag_setting(handle, "ai-assistant", "quick-jump", cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    drag_setting(handle, "ai-assistant", "quick-jump", cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    press_setting(handle, "toolbar-visible-quick-jump", cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    category_settings::reveal_setting(handle, 2, "settings-toolbar-layout", cx)?;
    polish::capture(handle, "toolbar-settings", cx)?;
    completed.push("drag-controls-save-layout-for-independent-restart");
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
