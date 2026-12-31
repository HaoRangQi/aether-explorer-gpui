use super::*;
use crate::state::{list_columns::Column, projection::Sort};
use serde_json::Value;
use settings_controls::{bounds, saved};

const CUSTOM_COLUMNS: &[&str] = &[
    "modified",
    "name",
    "kind",
    "created",
    "extension",
    "directory",
    "tags",
];
const RESIZED_NAME: f32 = 356.;
// 列宽按逻辑尺寸存储；默认缩放下的拖动距离和实际表头宽度都按新基准验收。
const LIST_SCALE: f32 = 0.8;

fn ax_node(handle: AnyWindowHandle, id: &str, cx: &mut AsyncApp) -> Result<Option<Value>> {
    draw(handle, cx)?;
    let tree = handle
        .update(cx, |_, window, _| window.debug_a11y_tree_json())?
        .context("list-columns requires GPUI_A11Y_ACTIVE=1")?;
    let tree: Value = serde_json::from_str(&tree)?;
    Ok(tree["nodes"]
        .as_object()
        .context("AX tree has no nodes")?
        .values()
        .find(|node| node["element_id"] == format!("Name(\"{id}\")"))
        .cloned())
}

pub(super) fn checkbox_state(
    handle: AnyWindowHandle,
    id: &str,
    expected: &str,
    cx: &mut AsyncApp,
) -> Result<()> {
    let node = ax_node(handle, id, cx)?.with_context(|| format!("{id} is missing from AX"))?;
    ensure!(
        node["aria"]["role"] == "CheckBox" && node["aria"]["toggled"] == expected,
        "{id} does not expose checkbox state {expected}: {node}"
    );
    Ok(())
}

pub(super) fn check_id(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    pane_index: usize,
    name: Option<&str>,
    cx: &mut AsyncApp,
) -> Result<String> {
    inspect(handle, entity, cx, |this, _, _| {
        let pane = &this.tab().panes[pane_index];
        match name {
            None => Some(format!("file-check-all-{}", pane.id)),
            Some(name) => pane
                .entries
                .iter()
                .find(|entry| entry.display_name == name)
                .map(|entry| format!("file-check-{}-{}", pane.id, entry.key.0.stable_key())),
        }
    })?
    .context("checkbox fixture entry is missing")
}

fn selected(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    pane_index: usize,
    cx: &mut AsyncApp,
) -> Result<usize> {
    inspect(handle, entity, cx, |this, _, _| {
        this.tab().panes[pane_index].selection.selected.len()
    })
}

fn assert_columns(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    expected: &[&str],
    cx: &mut AsyncApp,
) -> Result<()> {
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            this.settings.values["listColumns"].clone()
        })? == json!(expected),
        "visible columns do not match {expected:?}"
    );
    let pane = inspect(handle, entity, cx, |this, _, _| this.tab().active_pane())?;
    let mut right = None;
    for id in expected {
        let header = bounds(handle, format!("list-heading-{pane}-{id}"))?;
        if let Some(previous) = right {
            ensure!(
                header.left() >= previous - px(1.),
                "column {id} is out of order or overlaps the previous column"
            );
        }
        right = Some(header.right());
    }
    Ok(())
}

async fn checkboxes(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let all = check_id(handle, entity, 0, None, cx)?;
    let folder = check_id(handle, entity, 0, Some("destination"), cx)?;
    let alpha = check_id(handle, entity, 0, Some("alpha.txt"), cx)?;
    checkbox_state(handle, &all, "False", cx)?;
    click(handle, folder.clone(), cx)?;
    checkbox_state(handle, &folder, "True", cx)?;
    checkbox_state(handle, &all, "Mixed", cx)?;
    ensure!(
        selected(handle, entity, 0, cx)? == 1
            && inspect(handle, entity, cx, |this, _, _| {
                this.tab().panes.len() == 1
                    && this.tab().pane().location
                        == aether_core::Location::Local(root.to_path_buf())
            })?,
        "folder checkbox opened a directory or changed row selection twice"
    );
    click(handle, alpha.clone(), cx)?;
    ensure!(
        selected(handle, entity, 0, cx)? == 2,
        "checkbox replaced the existing selection"
    );
    click(handle, all.clone(), cx)?;
    checkbox_state(handle, &all, "True", cx)?;
    ensure!(
        selected(handle, entity, 0, cx)? == 5,
        "mixed header did not select all five entries"
    );
    click(handle, all.clone(), cx)?;
    checkbox_state(handle, &all, "False", cx)?;
    key(handle, "cmd-a", cx)?;
    checkbox_state(handle, &all, "True", cx)?;
    key(handle, "cmd-shift-a", cx)?;
    checkbox_state(handle, &all, "False", cx)?;
    click(handle, alpha.clone(), cx)?;
    key(handle, "cmd-alt-a", cx)?;
    ensure!(
        selected(handle, entity, 0, cx)? == 4,
        "invert selection did not use the same selection state"
    );
    checkbox_state(handle, &alpha, "False", cx)?;
    checkbox_state(handle, &all, "Mixed", cx)?;
    key(handle, "cmd-shift-a", cx)?;
    completed.push(
        "list-checkboxes-preserve-folder-navigation-and-share-tristate-selection-with-shortcuts",
    );

    click(handle, "dual-layout", cx)?;
    wait(handle, entity, cx, "dual list checkboxes", |this| {
        this.tab().panes.len() == 2
            && this
                .tab()
                .panes
                .iter()
                .all(|pane| pane.loading == LoadState::Ready)
    })
    .await?;
    let right_beta = check_id(handle, entity, 1, Some("beta.txt"), cx)?;
    click(handle, alpha, cx)?;
    click(handle, right_beta.clone(), cx)?;
    ensure!(
        selected(handle, entity, 0, cx)? == 1 && selected(handle, entity, 1, cx)? == 1,
        "same-path dual list checkboxes share a selection"
    );
    click(handle, all, cx)?;
    ensure!(
        selected(handle, entity, 0, cx)? == 5 && selected(handle, entity, 1, cx)? == 1,
        "left select-all changed the right selection"
    );
    checkbox_state(handle, &right_beta, "True", cx)?;
    handle.update(cx, |_, window, _| window.resize(size(px(900.), px(600.))))?;
    polish::frames(handle, cx, 6).await?;
    let right = inspect(handle, entity, cx, |this, _, _| {
        this.pointer.panes.borrow().get(&1).copied()
    })?
    .context("right list viewport missing")?;
    zoom::scroll(
        handle,
        point(right.center().x, right.bottom() - px(5.)),
        ScrollDelta::Pixels(point(px(-240.), px(0.))),
        false,
        cx,
    )?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            this.tab().browsers[0].table_scroll.offset().x == px(0.)
                && this.tab().browsers[1].table_scroll.offset().x < px(0.)
        })?,
        "horizontal scrolling did not stay in the pointed dual list"
    );
    polish::capture(handle, "list-columns-dual-narrow-horizontal-scroll", cx)?;
    click(handle, ("dual-pane-header", 0usize), cx)?;
    click(handle, "dual-layout", cx)?;
    key(handle, "cmd-shift-a", cx)?;
    handle.update(cx, |_, window, _| window.resize(size(px(1400.), px(850.))))?;
    polish::frames(handle, cx, 6).await?;
    completed.push("dual-list-checkboxes-and-horizontal-scroll-stay-with-their-browser");

    key(handle, "cmd-3", cx)?;
    let folder = check_id(handle, entity, 0, Some("destination"), cx)?;
    click(handle, folder, cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.tab().pane_indices(0))? == [0],
        "Miller checkbox expanded the folder"
    );
    row(handle, entity, "destination", Modifiers::default(), 1, cx)?;
    wait(handle, entity, cx, "Miller checkbox child", |this| {
        this.tab().pane_indices(0).len() == 2 && this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    // 收起的第二个浏览器仍保留自己的窗格，不能按全局下标推断子列。
    let child_index = entity.read_with(cx, |this, _| this.tab().pane_indices(0)[1]);
    let child = check_id(handle, entity, child_index, Some("child.txt"), cx)?;
    click(handle, child, cx)?;
    ensure!(
        selected(handle, entity, 0, cx)? == 1 && selected(handle, entity, child_index, cx)? == 1,
        "child checkbox discarded the parent Miller selection"
    );
    let child_all = check_id(handle, entity, child_index, None, cx)?;
    click(handle, child_all, cx)?;
    ensure!(
        selected(handle, entity, 0, cx)? == 1 && selected(handle, entity, child_index, cx)? == 0,
        "Miller select-all changed the parent column"
    );
    polish::capture(handle, "list-columns-miller-checkboxes", cx)?;
    key(handle, "cmd-1", cx)?;
    go(handle, entity, root, cx).await?;
    key(handle, "cmd-shift-a", cx)?;
    completed.push("Miller-checkboxes-select-without-opening-and-keep-parent-column-state");
    Ok(())
}

async fn wheel_axes(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    // 前一项收藏操作的通知会遮住窄窗底部滚动条；等待它自然结束再测滚动。
    wait(
        handle,
        entity,
        cx,
        "previous favorite notice expiry",
        |this| this.notice.current.is_none(),
    )
    .await?;
    let directory = root.join("wheel-axes");
    std::fs::create_dir_all(&directory)?;
    for index in 0..50 {
        std::fs::write(
            directory.join(format!("row-{index:02}.txt")),
            b"scroll fixture\n",
        )?;
    }
    go(handle, entity, &directory, cx).await?;
    handle.update(cx, |_, window, _| window.resize(size(px(900.), px(600.))))?;
    click(handle, "dual-layout", cx)?;
    wait(handle, entity, cx, "dual list wheel fixture", |this| {
        this.tab().panes.len() == 2
            && this
                .tab()
                .panes
                .iter()
                .all(|pane| pane.loading == LoadState::Ready)
    })
    .await?;
    click(handle, ("dual-pane-header", 1usize), cx)?;
    go(handle, entity, &directory, cx).await?;
    polish::frames(handle, cx, 6).await?;
    let (horizontal, vertical, viewport) = inspect(handle, entity, cx, |this, _, _| {
        let right = this.tab().pane_for_browser(1);
        (
            this.tab().browsers[1].table_scroll.clone(),
            this.tab().panes[right]
                .scroll
                .0
                .borrow()
                .base_handle
                .clone(),
            this.pointer.panes.borrow().get(&right).copied(),
        )
    })?;
    let viewport = viewport.context("right wheel fixture viewport missing")?;
    horizontal.set_offset(Point::default());
    vertical.set_offset(Point::default());
    draw(handle, cx)?;
    ensure!(
        vertical.max_offset().y > px(300.),
        "wheel fixture does not overflow vertically"
    );
    let left_before = inspect(handle, entity, cx, |this, _, _| {
        (
            this.tab().browsers[0].table_scroll.offset(),
            this.tab().panes[this.tab().pane_for_browser(0)].scroll_offset(),
        )
    })?;
    for delta in [
        ScrollDelta::Pixels(point(px(-90.), px(-120.))),
        ScrollDelta::Lines(point(0., -3.)),
    ] {
        let before = vertical.offset();
        zoom::scroll(handle, viewport.center(), delta, false, cx)?;
        ensure!(
            vertical.offset().y < before.y && horizontal.offset().x == px(0.),
            "file content wheel must move only vertically: x={:?}, y={:?} -> {:?}",
            horizontal.offset(),
            before,
            vertical.offset()
        );
    }
    for delta in [
        ScrollDelta::Pixels(point(px(-80.), px(0.))),
        ScrollDelta::Lines(point(-3., 0.)),
    ] {
        let before = vertical.offset();
        zoom::scroll(handle, viewport.center(), delta, false, cx)?;
        ensure!(
            vertical.offset() == before && horizontal.offset().x == px(0.),
            "horizontal wheel over file content must not move either scroll axis"
        );
    }
    for y in [-10000., -100., 10000., 100.] {
        zoom::scroll(
            handle,
            viewport.center(),
            ScrollDelta::Pixels(point(px(-80.), px(y))),
            false,
            cx,
        )?;
        ensure!(
            horizontal.offset().x == px(0.),
            "vertical boundary leaked into horizontal scrolling"
        );
    }
    let track = point(viewport.center().x, viewport.bottom() - px(5.));
    let y_before = vertical.offset();
    for delta in [
        ScrollDelta::Lines(point(0., -3.)),
        ScrollDelta::Pixels(point(px(-80.), px(0.))),
    ] {
        let before = horizontal.offset();
        zoom::scroll(handle, track, delta, false, cx)?;
        ensure!(
            horizontal.offset().x < before.x && vertical.offset() == y_before,
            "bottom scrollbar wheel must move only horizontally"
        );
    }
    zoom::scroll(
        handle,
        track,
        ScrollDelta::Pixels(point(px(10000.), px(0.))),
        false,
        cx,
    )?;
    let table_bounds = horizontal.bounds();
    let start = point(table_bounds.left() + px(20.), track.y);
    let end = point(table_bounds.right() - px(1.), track.y);
    let reset_offset = horizontal.offset();
    polish::move_pointer(handle, start, cx)?;
    polish::frames(handle, cx, 6).await?;
    polish::capture(handle, "list-columns-scrollbar-before-drag", cx)?;
    drag_start(handle, start, end, cx)?;
    let dragging_offset = horizontal.offset();
    polish::frames(handle, cx, 6).await?;
    drag_release(handle, end, cx)?;
    polish::frames(handle, cx, 3).await?;
    ensure!(
        (horizontal.offset().x + horizontal.max_offset().x).abs() < px(3.),
        "bottom scrollbar drag lost its range: reset={reset_offset:?}, dragging={dragging_offset:?}, final={:?}, max={:?}, pane={viewport:?}, table={:?}, start={start:?}, end={end:?}, vertical={y_before:?} -> {:?}, vertical_bounds={:?}",
        horizontal.offset(),
        horizontal.max_offset(),
        horizontal.bounds(),
        vertical.offset(),
        vertical.bounds()
    );
    ensure!(
        vertical.offset() == y_before,
        "bottom scrollbar drag moved the vertical list: {y_before:?} -> {:?}, pane={viewport:?}, table={:?}, start={start:?}, end={end:?}",
        vertical.offset(),
        horizontal.bounds()
    );
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            (
                this.tab().browsers[0].table_scroll.offset(),
                this.tab().panes[this.tab().pane_for_browser(0)].scroll_offset(),
            )
        })? == left_before,
        "right list wheel or scrollbar drag moved the opposite browser"
    );
    polish::capture(handle, "list-columns-dual-wheel-axis-isolation", cx)?;
    click(handle, ("dual-pane-header", 0usize), cx)?;
    click(handle, "dual-layout", cx)?;
    go(handle, entity, root, cx).await?;
    handle.update(cx, |_, window, _| window.resize(size(px(1400.), px(850.))))?;
    completed.push("content-wheel-and-vertical-edges-never-pan-horizontal-bottom-track-wheel-and-drag-stay-isolated");
    Ok(())
}

fn drag_start(
    handle: AnyWindowHandle,
    start: Point<Pixels>,
    target: Point<Pixels>,
    cx: &mut AsyncApp,
) -> Result<()> {
    polish::move_pointer(handle, start, cx)?;
    handle.update(cx, |_, window, cx| {
        window.dispatch_event(
            PlatformInput::MouseDown(MouseDownEvent {
                position: start,
                button: MouseButton::Left,
                modifiers: Modifiers::default(),
                click_count: 1,
                first_mouse: false,
            }),
            cx,
        );
    })?;
    draw(handle, cx)?;
    for step in 1..=6 {
        let position = start + (target - start) * (step as f32 / 6.);
        handle.update(cx, |_, window, cx| {
            window.dispatch_event(
                PlatformInput::MouseMove(MouseMoveEvent {
                    position,
                    modifiers: Modifiers::default(),
                    pressed_button: Some(MouseButton::Left),
                }),
                cx,
            );
        })?;
        draw(handle, cx)?;
    }
    Ok(())
}

fn drag_release(handle: AnyWindowHandle, target: Point<Pixels>, cx: &mut AsyncApp) -> Result<()> {
    handle.update(cx, |_, window, cx| {
        window.dispatch_event(
            PlatformInput::MouseUp(MouseUpEvent {
                position: target,
                button: MouseButton::Left,
                modifiers: Modifiers::default(),
                click_count: 1,
            }),
            cx,
        );
    })?;
    draw(handle, cx)
}

async fn resize_name(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    saved(handle, entity, cx).await?;
    let (pane, width, revision, sort, descending) = inspect(handle, entity, cx, |this, _, _| {
        (
            this.tab().active_pane(),
            Column::Name.width(&this.settings),
            this.settings.revision,
            this.tab().browser().sort,
            this.tab().browser().descending,
        )
    })?;
    let start = bounds(handle, format!("list-resize-{pane}-name"))?.center();
    let target = start + point(px((RESIZED_NAME - width) * LIST_SCALE), px(0.));
    drag_start(handle, start, target, cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            this.assets
                .list_column_resize
                .is_some_and(|draft| (draft.preview_width - RESIZED_NAME).abs() < 0.5)
                && Column::Name.width(&this.settings) == width
                && this
                    .services
                    .store
                    .load_settings()
                    .is_ok_and(|settings| settings.revision == revision)
        })?,
        "dragging persisted early or failed to preview the name width"
    );
    ensure!(
        (f32::from(
            bounds(handle, format!("list-heading-{pane}-name"))?
                .size
                .width
        ) - RESIZED_NAME * LIST_SCALE)
            .abs()
            < 1.,
        "name divider preview did not change the rendered header width"
    );
    drag_release(handle, target, cx)?;
    saved(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            this.assets.list_column_resize.is_none()
                && Column::Name.width(&this.settings) == RESIZED_NAME
                && this.settings.revision == revision + 1
                && this.tab().browser().sort == sort
                && this.tab().browser().descending == descending
                && this
                    .services
                    .store
                    .load_settings()
                    .is_ok_and(|settings| Column::Name.width(&settings) == RESIZED_NAME)
        })?,
        "divider release did not save exactly once, or it also sorted the list"
    );
    let start = bounds(handle, format!("list-resize-{pane}-name"))?.center();
    let target = start + point(px(45.), px(0.));
    drag_start(handle, start, target, cx)?;
    key(handle, "escape", cx)?;
    drag_release(handle, target, cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            this.assets.list_column_resize.is_none()
                && Column::Name.width(&this.settings) == RESIZED_NAME
                && this.settings.revision == revision + 1
        })?,
        "Escape persisted or retained the column width draft"
    );
    ensure!(
        (f32::from(
            bounds(handle, format!("list-heading-{pane}-name"))?
                .size
                .width
        ) - RESIZED_NAME * LIST_SCALE)
            .abs()
            < 1.,
        "Escape did not restore the saved header geometry"
    );
    completed.push("column-divider-previews-without-saving-commits-once-and-Escape-restores-width");
    Ok(())
}

async fn resize_last_column(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    saved(handle, entity, cx).await?;
    let (width, revision, sort, descending) = inspect(handle, entity, cx, |this, _, _| {
        (
            Column::Kind.width(&this.settings),
            this.settings.revision,
            this.tab().browser().sort,
            this.tab().browser().descending,
        )
    })?;
    let expected = width + 36.;
    let pane = entity.read_with(cx, |this, _| this.tab().active_pane());
    let start = bounds(handle, format!("list-resize-{pane}-kind"))?.center();
    let target = start + point(px(36. * LIST_SCALE), px(0.));
    polish::move_pointer(handle, start, cx)?;
    polish::capture(handle, "list-columns-last-divider-hover", cx)?;
    drag_start(handle, start, target, cx)?;
    ensure!(
        (f32::from(
            bounds(handle, format!("list-heading-{pane}-kind"))?
                .size
                .width
        ) - expected * LIST_SCALE)
            .abs()
            < 1.
            && inspect(handle, entity, cx, |this, _, _| {
                Column::Kind.width(&this.settings) == width && this.settings.revision == revision
            })?,
        "pane {pane} did not preview last-column width {expected} at revision {revision}"
    );
    drag_release(handle, target, cx)?;
    saved(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            this.assets.list_column_resize.is_none()
                && Column::Kind.width(&this.settings) == expected
                && this.settings.revision == revision + 1
                && this.tab().browser().sort == sort
                && this.tab().browser().descending == descending
                && this
                    .services
                    .store
                    .load_settings()
                    .is_ok_and(|stored| Column::Kind.width(&stored) == expected)
        })?,
        "last-column drag did not persist once or changed the list sort"
    );
    completed.push("quiet-last-column-divider-keeps-hover-drag-preview-and-persisted-width");
    Ok(())
}

async fn setting_click(handle: AnyWindowHandle, id: &str, cx: &mut AsyncApp) -> Result<()> {
    category_settings::reveal_setting(handle, 1, id.to_owned(), cx)?;
    click(handle, id.to_owned(), cx)?;
    polish::frames(handle, cx, 3).await
}

async fn setting_double_click(handle: AnyWindowHandle, id: &str, cx: &mut AsyncApp) -> Result<()> {
    category_settings::reveal_setting(handle, 1, id.to_owned(), cx)?;
    draw(handle, cx)?;
    let bounds = bounds(handle, id.to_owned())?;
    pointer(handle, bounds.center(), Modifiers::default(), 2, cx)?;
    polish::frames(handle, cx, 3).await
}

async fn column_settings(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    click(handle, "settings", cx)?;
    click(handle, ("settings-section", 1usize), cx)?;
    setting_double_click(handle, "list-columns-reset", cx).await?;
    saved(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            Column::visible(&this.settings) == Column::DEFAULT_VISIBLE
                && Column::Name.width(&this.settings) == 280.
                && this.settings.bool("listCheckboxes")
        })?,
        "reset did not restore default columns, width, and checkboxes"
    );
    setting_click(handle, "list-column-visible-ordinal", cx).await?;
    saved(handle, entity, cx).await?;
    click(handle, "settings-back-to-files", cx)?;
    assert_columns(
        handle,
        entity,
        &["name", "modified", "size", "kind", "ordinal"],
        cx,
    )?;
    let order = |cx: &mut AsyncApp| {
        entity.read_with(cx, |this, _| {
            (this.tab().browser().sort, this.tab().browser().descending)
        })
    };
    let before = order(cx);
    let pane = entity.read_with(cx, |this, _| this.tab().active_pane());
    click(handle, format!("list-heading-{pane}-ordinal"), cx)?;
    polish::frames(handle, cx, 6).await?;
    ensure!(before == order(cx), "ordinal header changed the sort");
    polish::capture(handle, "list-ordinal", cx)?;
    completed.push("optional-ordinal-column-keeps-current-sort");
    click(handle, "settings", cx)?;
    click(handle, ("settings-section", 1usize), cx)?;
    setting_click(handle, "list-column-visible-ordinal", cx).await?;
    for id in ["created", "extension", "directory", "tags"] {
        setting_click(handle, &format!("list-column-visible-{id}"), cx).await?;
    }
    setting_click(handle, "list-column-visible-size", cx).await?;
    category_settings::reveal_setting(handle, 1, "list-column-setting-name", cx)?;
    settings_navigation_reorder::drag(
        handle,
        "list-column-drag-name",
        "list-column-setting-modified",
        cx,
    )?;
    setting_click(handle, "list-column-visible-name", cx).await?;
    saved(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            this.settings.values["listColumns"] == json!(CUSTOM_COLUMNS)
                && this
                    .services
                    .store
                    .load_settings()
                    .is_ok_and(|settings| settings.values["listColumns"] == json!(CUSTOM_COLUMNS))
        })?,
        "column display/order controls did not persist, or the required name column was hidden"
    );
    category_settings::reveal_setting(handle, 1, "settings-list-columns", cx)?;
    polish::capture(handle, "list-columns-settings-order-and-visibility", cx)?;
    setting_click(handle, "listCheckboxes", cx).await?;
    saved(handle, entity, cx).await?;
    click(handle, "settings-back-to-files", cx)?;
    let pane = entity.read_with(cx, |this, _| this.tab().active_pane());
    let all = check_id(handle, entity, pane, None, cx)?;
    ensure!(
        ax_node(handle, &all, cx)?.is_none(),
        "checkbox setting did not remove the file checkbox control"
    );
    assert_columns(handle, entity, CUSTOM_COLUMNS, cx)?;
    click(handle, "settings", cx)?;
    click(handle, ("settings-section", 1usize), cx)?;
    setting_click(handle, "listCheckboxes", cx).await?;
    saved(handle, entity, cx).await?;
    click(handle, "settings-back-to-files", cx)?;
    checkbox_state(handle, &all, "False", cx)?;
    completed.push(
        "settings-show-hide-reorder-required-name-checkbox-toggle-and-reset-control-the-real-table",
    );
    Ok(())
}

async fn favorites(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "initial favorite projection", |this| {
        !this.sidebar.projection_pending_for_test()
    })
    .await?;
    let before = inspect(handle, entity, cx, |this, _, _| {
        this.sidebar.is_favorite(&this.tab().pane().location)
    })?;
    click(handle, "favorite-current-path", cx)?;
    wait(handle, entity, cx, "favorite star refresh", |this| {
        this.sidebar.is_favorite(&this.tab().pane().location) != before
    })
    .await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            this.services
                .store
                .favorites()
                .is_ok_and(|favorites| favorites.contains(&this.tab().pane().location) != before)
        })?,
        "favorite star changed without persisting the folder"
    );
    let expected = if before {
        ["收藏当前目录", "Add current folder to Favorites"]
    } else {
        ["取消收藏当前目录", "Remove current folder from Favorites"]
    };
    let node = ax_node(handle, "favorite-current-path", cx)?
        .context("favorite button is missing from AX")?;
    ensure!(
        node["aria"]["label"]
            .as_str()
            .is_some_and(|label| expected.contains(&label)),
        "favorite button label did not describe its current action: {node}"
    );
    polish::move_pointer(handle, point(px(800.), px(20.)), cx)?;
    polish::capture(handle, "list-columns-favorite-active-path-outline", cx)?;
    entity.update(cx, |this, cx| this.refresh_sidebar_tags(cx));
    wait(handle, entity, cx, "favorite reread", |this| {
        !this.sidebar.projection_pending_for_test()
    })
    .await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .sidebar
            .is_favorite(&this.tab().pane().location)
            != before)?,
        "favorite projection lost its stored state after reload"
    );
    click(handle, "favorite-current-path", cx)?;
    wait(handle, entity, cx, "favorite restored", |this| {
        this.sidebar.is_favorite(&this.tab().pane().location) == before
    })
    .await?;
    completed.push("toolbar-favorite-store-projection-and-action-label-update-and-reload-together");
    Ok(())
}

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "list column fixture", |this| {
        this.tab().pane().loading == LoadState::Ready && this.tab().pane().projected.keys.len() == 5
    })
    .await?;
    handle.update(cx, |_, window, _| window.resize(size(px(1400.), px(850.))))?;
    key(handle, "cmd-1", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .settings
            .bool("listCheckboxes"))?,
        "file checkboxes are disabled by default"
    );
    assert_columns(handle, entity, &["name", "modified", "size", "kind"], cx)?;
    ensure!(
        (f32::from(bounds(handle, "list-heading-0-name")?.size.width) - 280. * LIST_SCALE).abs()
            < 1.,
        "name column consumed the extra width of a wide window"
    );
    polish::capture(handle, "list-columns-default-wide", cx)?;
    click(handle, "list-heading-0-modified", cx)?;
    wait(handle, entity, cx, "header modified sort", |this| {
        this.tab().browser().sort == Sort::Modified
    })
    .await?;
    click(handle, "list-heading-0-modified", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .tab()
            .browser()
            .descending)?,
        "second header click did not reverse the sort"
    );
    click(handle, "list-heading-0-name", cx)?;
    wait(handle, entity, cx, "header name sort", |this| {
        this.tab().browser().sort == Sort::Name
    })
    .await?;
    checkboxes(handle, entity, root, completed, cx).await?;
    resize_last_column(handle, entity, completed, cx).await?;
    resize_name(handle, entity, completed, cx).await?;
    column_settings(handle, entity, completed, cx).await?;
    resize_name(handle, entity, completed, cx).await?;
    assert_columns(handle, entity, CUSTOM_COLUMNS, cx)?;
    favorites(handle, entity, completed, cx).await?;
    polish::capture(handle, "list-columns-custom-wide", cx)?;
    wheel_axes(handle, entity, root, completed, cx).await?;
    entity.update(cx, |this, cx| this.reload_settings(cx));
    polish::frames(handle, cx, 12).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            this.settings.values["listColumns"] == json!(CUSTOM_COLUMNS)
                && Column::Name.width(&this.settings) == RESIZED_NAME
                && this.settings.bool("listCheckboxes")
        })?,
        "settings reload lost custom column configuration"
    );
    completed.push("header-sort-and-fixed-name-width-survive-custom-columns-and-settings-reload");
    Ok(())
}

pub(super) async fn reload(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "list columns process restart", |this| {
        this.tab().pane().loading == LoadState::Ready
            && this.settings.values["listColumns"] == json!(CUSTOM_COLUMNS)
            && Column::Name.width(&this.settings) == RESIZED_NAME
            && this.settings.bool("listCheckboxes")
    })
    .await?;
    handle.update(cx, |_, window, _| window.resize(size(px(1400.), px(850.))))?;
    key(handle, "cmd-1", cx)?;
    assert_columns(handle, entity, CUSTOM_COLUMNS, cx)?;
    ensure!(
        (f32::from(bounds(handle, "list-heading-0-name")?.size.width) - RESIZED_NAME * LIST_SCALE)
            .abs()
            < 1.,
        "process restart did not restore the saved name width in the actual table"
    );
    polish::capture(handle, "list-columns-process-restart", cx)?;
    completed
        .push("process-startup-restores-column-order-visibility-width-and-checkbox-preference");
    Ok(())
}
