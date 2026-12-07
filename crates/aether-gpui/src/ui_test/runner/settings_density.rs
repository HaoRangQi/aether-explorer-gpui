use super::*;
use crate::theme;
use gpui_kit_material::tokens::typography::TypeRole;
use serde_json::Value;
use settings_controls::{bounds, focus_slider, saved, visible_value};

const COLOR_GROUPS: &[&[&str]] = &[
    &[
        "colorTextPrimary",
        "colorTextSecondary",
        "colorSelectedFg",
        "colorHoverFg",
    ],
    &[
        "colorAppBg",
        "colorPanelBg",
        "colorSearchBg",
        "colorSelectedBg",
        "colorHoverBg",
    ],
    &["colorIcon", "colorActiveIconBg", "colorTagSelected"],
    &["colorBorder", "colorDivider", "colorShadow"],
];

fn focused_slider(handle: AnyWindowHandle, cx: &mut AsyncApp) -> Result<Value> {
    draw(handle, cx)?;
    let tree = handle
        .update(cx, |_, window, _| window.debug_a11y_tree_json())?
        .context("settings-density requires GPUI_A11Y_ACTIVE=1")?;
    let tree: Value = serde_json::from_str(&tree)?;
    let focus = tree["gpui_focus"]
        .as_str()
        .context("typography slider has no AX focus")?;
    let aria = tree["nodes"][focus]["aria"].clone();
    ensure!(aria["role"] == "Slider", "focus is not a slider: {aria}");
    Ok(aria)
}

async fn persisted(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    setting: &str,
    expected: f64,
    cx: &mut AsyncApp,
) -> Result<()> {
    saved(handle, entity, cx).await?;
    let (current, stored) = inspect(handle, entity, cx, |this, _, _| {
        (
            this.settings.number(setting),
            this.services
                .store
                .load_settings()
                .map(|settings| settings.number(setting)),
        )
    })?;
    ensure!(
        current == expected && stored? == expected,
        "{setting} did not persist {expected}; current={current}"
    );
    Ok(())
}

async fn keyboard_controls(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    for (setting, minimum, maximum, step, default) in [
        ("fontSize", 12., 20., 1., 14.),
        ("fontWeight", 300., 700., 100., 400.),
    ] {
        persisted(handle, entity, setting, default, cx).await?;
        focus_slider(handle, 0, setting, cx)?;
        let aria = focused_slider(handle, cx)?;
        ensure!(
            aria["min_numeric_value"] == minimum
                && aria["max_numeric_value"] == maximum
                && aria["numeric_value_step"] == step,
            "{setting} exposes the wrong range or step: {aria}"
        );
        key(handle, "home", cx)?;
        persisted(handle, entity, setting, minimum, cx).await?;
        key(handle, "left", cx)?;
        persisted(handle, entity, setting, minimum, cx).await?;
        key(handle, "right", cx)?;
        persisted(handle, entity, setting, minimum + step, cx).await?;
        key(handle, "end", cx)?;
        key(handle, "right", cx)?;
        persisted(handle, entity, setting, maximum, cx).await?;
        let value = visible_value(handle, &format!("settings-slider-value-{setting}"), cx)?;
        ensure!(
            if setting == "fontWeight" {
                matches!(value.as_str(), "粗体" | "Bold")
            } else {
                value.contains(&format!("{maximum:.0}"))
            },
            "{setting} lost its visible numeric value: {value}"
        );
        let reset = format!("settings-slider-reset-{setting}");
        category_settings::reveal_setting(handle, 0, reset.clone(), cx)?;
        click(handle, reset, cx)?;
        persisted(handle, entity, setting, default, cx).await?;
    }
    completed.push("font-size-and-weight-keyboard-ranges-steps-clamping-save-and-reset");
    Ok(())
}

async fn stable_bounds(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    ids: &[ElementId],
    cx: &mut AsyncApp,
) -> Result<Vec<Bounds<Pixels>>> {
    let started = Instant::now();
    let mut previous = None;
    let mut unchanged = 0;
    loop {
        // 只接受本次重绘的探针，避免滚动前后的边界被拼成同一个网格。
        super::super::BOUNDS.with(|all| {
            let mut all = all.borrow_mut();
            for id in ids {
                all.remove(&(handle.window_id(), id.clone()));
            }
        });
        entity.update(cx, |_, cx| cx.notify());
        draw(handle, cx)?;
        let sample = ids
            .iter()
            .map(|id| bounds(handle, id.clone()))
            .collect::<Result<Vec<_>>>();
        if let Ok(items) = &sample {
            unchanged = if previous.as_ref() == Some(items) {
                unchanged + 1
            } else {
                0
            };
            if unchanged >= 3 {
                return sample;
            }
            previous = Some(items.clone());
        } else {
            unchanged = 0;
            previous = None;
        }
        ensure!(
            started.elapsed() < Duration::from_secs(2),
            "layout probes did not settle in one frame: ids={ids:?}, last={sample:?}"
        );
        polish::frames(handle, cx, 1).await?;
    }
}

async fn grid_geometry(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    ids: impl IntoIterator<Item = ElementId>,
    columns: usize,
    maximum_row: f32,
    cx: &mut AsyncApp,
) -> Result<()> {
    let ids = ids.into_iter().collect::<Vec<_>>();
    let mut probes = ids.clone();
    probes.push("settings-navigation".into());
    let mut items = stable_bounds(handle, entity, &probes, cx).await?;
    let nav = items.pop().unwrap();
    ensure!(items.len() >= columns, "grid has too few choices to check");
    let viewport = handle.update(cx, |_, window, _| window.viewport_size())?;
    let scroll = super::super::SETTINGS_SCROLLS.with(|all| {
        all.borrow()
            .get(&(handle.window_id(), 0))
            .map(|scroll| (scroll.bounds(), scroll.offset()))
    });
    let check = || -> Result<()> {
        for (index, item) in items.iter().enumerate() {
            let first = items[index / columns * columns];
            ensure!(
                (item.top() - first.top()).abs() < px(2.)
                    && item.left() >= nav.right()
                    && item.size.width > px(80.)
                    && item.size.height >= px(28.)
                    && item.size.height <= px(maximum_row),
                "grid item {index} ({}) has invalid geometry for {columns} columns: {item:?}, first={first:?}",
                ids[index]
            );
            if index % columns > 0 {
                ensure!(
                    item.left() >= items[index - 1].right(),
                    "grid choices overlap at item {index}: current={item:?}, previous={:?}, gap={:?}",
                    items[index - 1],
                    item.left() - items[index - 1].right()
                );
            }
            if index >= columns {
                ensure!(
                    item.top() >= items[index - columns].bottom()
                        && item.top() - items[index - columns].top() <= px(maximum_row + 24.),
                    "grid row {index} is overlapping or too loose: current={item:?}, previous={:?}, gap={:?}, stride={:?}, maximum_stride={}",
                    items[index - columns],
                    item.top() - items[index - columns].bottom(),
                    item.top() - items[index - columns].top(),
                    maximum_row + 24.
                );
            }
        }
        let final_row = items.last().unwrap().bottom() - items[0].top();
        ensure!(
            final_row <= px(items.len().div_ceil(columns) as f32 * (maximum_row + 24.)),
            "grid has excessive total height: {final_row:?}"
        );
        Ok(())
    };
    check().with_context(|| {
        format!(
            "stable grid snapshot: ids={ids:?}, items={items:?}, navigation={nav:?}, viewport={viewport:?}, content_scroll={scroll:?}"
        )
    })
}

async fn font_scroll_containment(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let fonts = super::super::FONT_SCROLLS
        .with(|all| all.borrow().get(&handle.window_id()).cloned())
        .context("font chooser did not register its scroll handle")?;
    let page = super::super::SETTINGS_SCROLLS
        .with(|all| all.borrow().get(&(handle.window_id(), 0)).cloned())
        .context("appearance page did not register its scroll handle")?;
    ensure!(
        fonts.max_offset().y > px(240.),
        "font fixture must overflow"
    );
    fonts.set_offset(Point::default());
    draw(handle, cx)?;
    let first = ElementId::from(("settings-font-option", 0usize));
    let before = stable_bounds(handle, entity, std::slice::from_ref(&first), cx).await?[0];
    let page_before = page.offset();
    for (name, delta, expected) in [
        (
            "trackpad down",
            ScrollDelta::Pixels(point(px(0.), px(-96.))),
            -1,
        ),
        ("wheel down", ScrollDelta::Lines(point(0., -2.)), -1),
        (
            "trackpad up",
            ScrollDelta::Pixels(point(px(0.), px(48.))),
            1,
        ),
        (
            "to bottom",
            ScrollDelta::Pixels(point(px(0.), -fonts.max_offset().y)),
            -1,
        ),
        ("at bottom", ScrollDelta::Lines(point(0., -3.)), 0),
        (
            "to top",
            ScrollDelta::Pixels(point(px(0.), fonts.max_offset().y)),
            1,
        ),
        ("at top", ScrollDelta::Lines(point(0., 3.)), 0),
    ] {
        let font_before = fonts.offset();
        zoom::scroll(handle, fonts.bounds().center(), delta, false, cx)?;
        polish::frames(handle, cx, 3).await?;
        let moved = fonts.offset().y - font_before.y;
        ensure!(
            page.offset() == page_before
                && match expected {
                    -1 => moved < px(0.),
                    1 => moved > px(0.),
                    _ => moved == px(0.),
                },
            "font scroll {name}: inner {font_before:?} -> {:?}, outer {page_before:?} -> {:?}, inner_max={:?}",
            fonts.offset(),
            page.offset(),
            fonts.max_offset()
        );
        if name == "trackpad down" {
            let after = stable_bounds(handle, entity, std::slice::from_ref(&first), cx).await?[0];
            ensure!(
                (after.top() - before.top() - moved).abs() < px(1.),
                "font offset changed without moving the painted choices: {before:?} -> {after:?}, delta={moved:?}"
            );
        }
    }
    let outside = point(page.bounds().right() - px(16.), fonts.bounds().center().y);
    ensure!(
        !fonts.bounds().contains(&outside),
        "outer scroll target is inside fonts"
    );
    zoom::scroll(
        handle,
        outside,
        ScrollDelta::Pixels(point(px(0.), px(48.))),
        false,
        cx,
    )?;
    polish::frames(handle, cx, 3).await?;
    ensure!(
        page.offset().y > page_before.y && fonts.offset() == Point::default(),
        "scrolling outside font choices must move only the settings page"
    );
    category_settings::reveal_setting(handle, 0, first, cx)?;
    Ok(())
}

async fn font_choices(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    mode: &str,
    width: f32,
    cx: &mut AsyncApp,
) -> Result<()> {
    category_settings::reveal_setting(handle, 0, "settings-font-choose", cx)?;
    click(handle, "settings-font-choose", cx)?;
    polish::frames(handle, cx, 12).await?;
    let count = inspect(handle, entity, cx, |this, _, _| this.fonts.len())?;
    ensure!(
        count >= 6,
        "font chooser has fewer than six installed fonts"
    );
    category_settings::reveal_setting(handle, 0, ("settings-font-option", 0usize), cx)?;
    grid_geometry(
        handle,
        entity,
        (0..6usize).map(|index| ("settings-font-option", index).into()),
        3,
        52.,
        cx,
    )
    .await?;
    polish::capture(
        handle,
        &format!("settings-font-chooser-{mode}-{width:.0}"),
        cx,
    )?;
    font_scroll_containment(handle, entity, cx).await?;
    click(handle, ("settings-font-option", 0usize), cx)?;
    saved(handle, entity, cx).await?;
    let selected = inspect(handle, entity, cx, |this, _, _| {
        let font = this.fonts[0].clone();
        (
            font.clone(),
            this.settings.string("fontFamily") == font
                && this
                    .services
                    .store
                    .load_settings()
                    .is_ok_and(|stored| stored.string("fontFamily") == font),
        )
    })?;
    ensure!(
        selected.1,
        "font choice did not persist the selected family"
    );
    category_settings::reveal_setting(handle, 0, "settings-font-current", cx)?;
    ensure!(
        visible_value(handle, "settings-font-current", cx)?.contains(&selected.0),
        "current-font label did not follow the selection"
    );
    polish::capture(
        handle,
        &format!("settings-density-fonts-{mode}-{width:.0}"),
        cx,
    )?;
    category_settings::reveal_setting(handle, 0, "settings-font-reset", cx)?;
    click(handle, "settings-font-reset", cx)?;
    saved(handle, entity, cx).await?;
    category_settings::reveal_setting(handle, 0, "settings-font-choose", cx)?;
    click(handle, "settings-font-choose", cx)?;
    click(handle, "settings-font-choose", cx)?;
    Ok(())
}

async fn layout_captures(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    category_settings::reveal_setting(handle, 0, "settings-advanced-colors-toggle", cx)?;
    click(handle, "settings-advanced-colors-toggle", cx)?;
    for (mode, mode_index) in [("light", 1usize), ("dark", 2usize)] {
        category_settings::reveal_setting(handle, 0, ("appearance-mode", mode_index), cx)?;
        click(handle, ("appearance-mode", mode_index), cx)?;
        saved(handle, entity, cx).await?;
        for (width, height, columns) in [(1200., 800., 3usize), (900., 600., 2usize)] {
            handle.update(cx, |_, window, _| {
                window.resize(size(px(width), px(height)))
            })?;
            polish::frames(handle, cx, 35).await?;
            category_settings::reveal_setting(handle, 0, "settings-advanced-colors", cx)?;
            for group in COLOR_GROUPS {
                category_settings::reveal_setting(
                    handle,
                    0,
                    format!("settings-color-{}", group[0]),
                    cx,
                )?;
                grid_geometry(
                    handle,
                    entity,
                    group
                        .iter()
                        .map(|key| format!("settings-color-{key}").into()),
                    columns,
                    90.,
                    cx,
                )
                .await?;
            }
            polish::capture(
                handle,
                &format!("settings-density-colors-{mode}-{width:.0}"),
                cx,
            )?;
            font_choices(handle, entity, mode, width, cx).await?;
            category_settings::reveal_setting(handle, 0, "settings-slider-value-gridWidth", cx)?;
            let first = bounds(handle, "settings-slider-gridWidth")?;
            let next = bounds(handle, "settings-slider-gridHeight")?;
            ensure!(
                (first.top() - next.top()).abs() < px(2.) && next.left() >= first.right(),
                "grid width and height controls do not share one row at {width}"
            );
            polish::capture(
                handle,
                &format!("settings-density-dimensions-{mode}-{width:.0}"),
                cx,
            )?;
        }
    }
    completed.push("fifteen-colors-use-three-wide-two-narrow-columns-and-fonts-always-use-three");
    completed.push("font-wheel-trackpad-and-scroll-edges-stay-in-chooser-outside-scrolls-page");
    completed
        .push("light-dark-1200-900-captures-cover-compact-colors-font-selection-and-dimensions");
    Ok(())
}

async fn reveal_navigation_button(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    index: usize,
    cx: &mut AsyncApp,
) -> Result<()> {
    let ids = [
        "settings-navigation".into(),
        ("settings-section", index).into(),
    ];
    for _ in 0..4 {
        let sampled = stable_bounds(handle, entity, &ids, cx).await?;
        let (viewport, button) = (sampled[0], sampled[1]);
        let delta = if button.top() < viewport.top() + px(8.) {
            viewport.top() + px(8.) - button.top()
        } else if button.bottom() > viewport.bottom() - px(8.) {
            viewport.bottom() - px(8.) - button.bottom()
        } else {
            return Ok(());
        };
        zoom::scroll(
            handle,
            viewport.center(),
            ScrollDelta::Pixels(point(px(0.), delta)),
            false,
            cx,
        )?;
    }
    let sampled = stable_bounds(handle, entity, &ids, cx).await?;
    anyhow::bail!(
        "navigation button {index} could not be revealed with shadow clearance: viewport={:?}, button={:?}",
        sampled[0],
        sampled[1]
    )
}

fn navigation_clearance(
    index: usize,
    button: Bounds<Pixels>,
    viewport: Bounds<Pixels>,
) -> Result<()> {
    let clearance = [
        button.left() - viewport.left(),
        button.top() - viewport.top(),
        viewport.right() - button.right(),
        viewport.bottom() - button.bottom(),
    ];
    ensure!(
        clearance.iter().all(|distance| *distance >= px(6.)),
        "navigation button {index} clips its shadow: button={button:?}, viewport={viewport:?}, clearance_left_top_right_bottom={clearance:?}, required=6px"
    );
    Ok(())
}

async fn navigation_marks(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    for (width, height) in [(1200., 800.), (900., 600.)] {
        handle.update(cx, |_, window, _| {
            window.resize(size(px(width), px(height)))
        })?;
        for selected in 0..7usize {
            reveal_navigation_button(handle, entity, selected, cx).await?;
            click(handle, ("settings-section", selected), cx)?;
            polish::frames(handle, cx, 20).await?;
            polish::move_pointer(
                handle,
                bounds(handle, "settings-back-to-files")?.center(),
                cx,
            )?;
            let mut ids = vec![
                "settings-navigation".into(),
                ("settings-section", selected).into(),
            ];
            ids.extend((0..7usize).map(|index| ("settings-nav-mark", index).into()));
            let sampled = stable_bounds(handle, entity, &ids, cx).await?;
            let (navigation, button) = (sampled[0], sampled[1]);
            navigation_clearance(selected, button, navigation)?;
            for (index, mark) in sampled[2..].iter().enumerate() {
                ensure!(
                    mark.size == size(px(28.), px(28.))
                        && mark.left() >= navigation.left()
                        && mark.right() <= navigation.right(),
                    "settings navigation mark {index} lost the shared 28px geometry: {mark:?}"
                );
            }
            if matches!(selected, 0 | 6) {
                polish::capture(
                    handle,
                    &format!("settings-navigation-selected-{selected}-{width:.0}"),
                    cx,
                )?;
                polish::move_pointer(handle, button.center(), cx)?;
                polish::frames(handle, cx, 20).await?;
                let hovered = stable_bounds(handle, entity, &ids[..2], cx).await?;
                navigation_clearance(selected, hovered[1], hovered[0])?;
                polish::capture(
                    handle,
                    &format!("settings-navigation-hover-{selected}-{width:.0}"),
                    cx,
                )?;
            }
        }
    }
    handle.update(cx, |_, window, _| window.resize(size(px(1200.), px(800.))))?;
    reveal_navigation_button(handle, entity, 0, cx).await?;
    click(handle, ("settings-section", 0usize), cx)?;
    completed.push("all-seven-settings-sections-retain-the-shared-navigation-mark");
    completed.push("selected-hover-navigation-keeps-six-pixel-shadow-clearance-wide-and-narrow");
    Ok(())
}

fn file_row_height(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<Pixels> {
    draw(handle, cx)?;
    inspect(handle, entity, cx, |this, _, _| {
        let pane = this.tab().pane();
        let key = pane
            .entries
            .iter()
            .find(|entry| entry.display_name == "alpha.txt")?
            .key
            .clone();
        this.pointer
            .rows
            .borrow()
            .get(&(pane.id, key))
            .map(|bounds| bounds.size.height)
    })?
    .context("typography fixture row was not painted")
}

async fn typography_effects(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    baseline_row: Pixels,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    category_settings::reveal_setting(handle, 0, "settings-font-preview", cx)?;
    let baseline_preview = bounds(handle, "settings-font-preview")?.size.height;
    let baseline_button = bounds(handle, "settings-font-choose")?.size.height;
    for (setting, expected) in [("fontSize", 20.), ("fontWeight", 700.)] {
        focus_slider(handle, 0, setting, cx)?;
        key(handle, "end", cx)?;
        persisted(handle, entity, setting, expected, cx).await?;
    }
    polish::frames(handle, cx, 25).await?;
    category_settings::reveal_setting(handle, 0, "settings-font-preview", cx)?;
    ensure!(
        bounds(handle, "settings-font-preview")?.size.height > baseline_preview
            && bounds(handle, "settings-font-choose")?.size.height > baseline_button,
        "font size changed settings values without growing the preview and Material button"
    );
    ensure!(
        inspect(handle, entity, cx, |_, window, _| {
            window.rem_size() == px(20.)
                && theme::text_size(14.) == px(20.)
                && theme::font_weight(FontWeight::NORMAL) == FontWeight(700.)
                && TypeRole::LabelLarge.scale().resolved_font_weight() == FontWeight(800.)
        })?,
        "application and Material typography did not follow size/weight settings"
    );
    for (mode, index) in [("light", 1usize), ("dark", 2usize)] {
        category_settings::reveal_setting(handle, 0, ("appearance-mode", index), cx)?;
        click(handle, ("appearance-mode", index), cx)?;
        saved(handle, entity, cx).await?;
        for (width, height) in [(1200., 800.), (900., 600.)] {
            handle.update(cx, |_, window, _| {
                window.resize(size(px(width), px(height)))
            })?;
            polish::frames(handle, cx, 25).await?;
            category_settings::reveal_setting(handle, 0, "settings-slider-value-fontSize", cx)?;
            for setting in ["fontSize", "fontWeight"] {
                let slider = bounds(handle, format!("settings-slider-{setting}"))?;
                let viewport = handle.update(cx, |_, window, _| window.viewport_size())?;
                ensure!(
                    slider.left() >= bounds(handle, "settings-navigation")?.right()
                        && slider.right() <= viewport.width
                        && slider.bottom() <= viewport.height,
                    "{setting} is clipped at size 20, weight 700, width {width}: {slider:?}"
                );
            }
            polish::capture(
                handle,
                &format!("settings-density-type20-weight700-{mode}-{width:.0}"),
                cx,
            )?;
        }
    }
    click(handle, "settings-back-to-files", cx)?;
    ensure!(
        file_row_height(handle, entity, cx)? > baseline_row,
        "large text did not grow the painted ultra-density file row"
    );
    polish::capture(handle, "settings-density-files-type20-weight700", cx)?;
    click(handle, "settings", cx)?;
    click(handle, ("settings-section", 0usize), cx)?;
    for (setting, expected) in [("fontSize", 14.), ("fontWeight", 400.)] {
        let reset = format!("settings-slider-reset-{setting}");
        category_settings::reveal_setting(handle, 0, reset.clone(), cx)?;
        click(handle, reset, cx)?;
        persisted(handle, entity, setting, expected, cx).await?;
    }
    click(handle, "settings-back-to-files", cx)?;
    ensure!(
        (file_row_height(handle, entity, cx)? - baseline_row).abs() < px(1.),
        "reset did not restore the painted file-row height"
    );
    completed.push("size-and-weight-update-material-preview-file-rows-and-reset-rendered-geometry");
    completed.push("size20-weight700-remains-usable-in-light-dark-wide-narrow-settings");
    Ok(())
}

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "settings density fixture", |this| {
        this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    handle.update(cx, |_, window, _| window.resize(size(px(1200.), px(800.))))?;
    go(handle, entity, root, cx).await?;
    key(handle, "cmd-1", cx)?;
    entity.update(cx, |this, cx| {
        this.set_setting("listDensity", "ultra".into(), cx)
    });
    saved(handle, entity, cx).await?;
    let baseline_row = file_row_height(handle, entity, cx)?;
    click(handle, "settings", cx)?;
    click(handle, ("settings-section", 0usize), cx)?;
    keyboard_controls(handle, entity, completed, cx).await?;
    navigation_marks(handle, entity, completed, cx).await?;
    layout_captures(handle, entity, completed, cx).await?;
    typography_effects(handle, entity, baseline_row, completed, cx).await?;
    entity.update(cx, |this, cx| {
        this.set_setting("listDensity", "normal".into(), cx)
    });
    saved(handle, entity, cx).await?;
    Ok(())
}
