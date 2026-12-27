use super::*;
use crate::state::{
    categories::{Filter, Kind},
    layout::GridRow,
};
use settings_controls::bounds;

type MediaFixture = (PathBuf, [u8; 3]);
const IMAGES: [(&str, &[u8], [u8; 3]); 3] = [
    (
        "blue-landscape.png",
        include_bytes!("../fixtures/grid-blue-landscape.png"),
        [32, 132, 196],
    ),
    (
        "coral-portrait.png",
        include_bytes!("../fixtures/grid-coral-portrait.png"),
        [224, 112, 72],
    ),
    (
        "green-square.png",
        include_bytes!("../fixtures/grid-green-square.png"),
        [72, 160, 116],
    ),
];

fn install_media(directory: &Path) -> Result<Vec<MediaFixture>> {
    std::fs::create_dir_all(directory)?;
    IMAGES
        .iter()
        .map(|(name, bytes, color)| {
            let path = directory.join(name);
            std::fs::write(&path, bytes)?;
            Ok((path, *color))
        })
        .collect()
}

fn media_paint(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    pane_index: usize,
    expected: &[MediaFixture],
    cx: &mut AsyncApp,
) -> Result<()> {
    draw(handle, cx)?;
    let cards = inspect(handle, entity, cx, |this, _, _| -> Result<_> {
        let pane = &this.tab().panes[pane_index];
        expected
            .iter()
            .map(|(path, color)| {
                let entry = pane
                    .entries
                    .iter()
                    .find(|entry| entry.path == *path)
                    .with_context(|| format!("missing media fixture {}", path.display()))?;
                let card = this
                    .pointer
                    .rows
                    .borrow()
                    .get(&(pane.id, entry.key.clone()))
                    .copied()
                    .with_context(|| format!("{} has no visible card", path.display()))?;
                Ok((
                    format!("{}-{}", pane.id, entry.key.0.stable_key()),
                    card,
                    *color,
                ))
            })
            .collect::<Result<Vec<_>>>()
    })??;
    let regions = cards
        .into_iter()
        .map(|(id, card, color)| {
            let image = bounds(handle, format!("grid-media-{id}"))?;
            let caption = bounds(handle, format!("grid-caption-{id}"))?;
            ensure!(
                image.size.width >= card.size.width * 0.95
                    && image.size.height >= card.size.height * 0.60,
                "media remained a corner thumbnail: card={card:?}, image={image:?}"
            );
            ensure!(
                caption.top() >= image.bottom() - px(1.)
                    && caption.bottom() <= card.bottom() + px(1.)
                    && caption.size.height >= px(30.),
                "image caption is clipped or painted over the image: {caption:?}"
            );
            Ok((image, color))
        })
        .collect::<Result<Vec<_>>>()?;
    handle.update(cx, |_, window, _| -> Result<()> {
        let rendered = window.render_to_image()?;
        let viewport = window.viewport_size();
        let scale_x = rendered.width() as f32 / f32::from(viewport.width);
        let scale_y = rendered.height() as f32 / f32::from(viewport.height);
        for (region, expected) in &regions {
            let left = (f32::from(region.left()) * scale_x).max(0.) as u32;
            let right = (f32::from(region.right()) * scale_x)
                .min(rendered.width() as f32) as u32;
            let top = (f32::from(region.top()) * scale_y).max(0.) as u32;
            let bottom = (f32::from(region.bottom()) * scale_y)
                .min(rendered.height() as f32) as u32;
            let mut matching = 0usize;
            for y in top..bottom {
                for x in left..right {
                    if rendered.get_pixel(x, y).0[..3]
                        .iter()
                        .zip(expected)
                        .all(|(actual, expected)| actual.abs_diff(*expected) <= 12)
                    {
                        matching += 1;
                    }
                }
            }
            let area = right.saturating_sub(left) as usize * bottom.saturating_sub(top) as usize;
            ensure!(
                area > 0 && matching as f32 / area as f32 >= 0.45,
                "the large media surface did not paint the source image: color={expected:?}, matching={matching}/{area}, region={region:?}"
            );
        }
        Ok(())
    })?
}

async fn wait_media(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    pane: usize,
    expected: &[MediaFixture],
    cx: &mut AsyncApp,
) -> Result<()> {
    let mut last = None;
    for _ in 0..300 {
        polish::frames(handle, cx, 1).await?;
        match media_paint(handle, entity, pane, expected, cx) {
            Ok(()) => return Ok(()),
            Err(error) => last = Some(error),
        }
    }
    Err(last.context("media paint was not sampled")?)
}

async fn move_pointer(
    handle: AnyWindowHandle,
    position: Point<Pixels>,
    cx: &mut AsyncApp,
) -> Result<()> {
    handle.update(cx, |_, window, cx| {
        window.dispatch_event(
            PlatformInput::MouseMove(MouseMoveEvent {
                position,
                modifiers: Modifiers::default(),
                pressed_button: None,
            }),
            cx,
        );
    })?;
    polish::frames(handle, cx, 6).await
}

async fn drag_to_end(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    browser: usize,
    cx: &mut AsyncApp,
) -> Result<()> {
    let scroll = inspect(handle, entity, cx, |this, _, _| {
        this.tab().browsers[browser].columns_scroll.clone()
    })?;
    let viewport = scroll.bounds();
    ensure!(
        scroll.max_offset().x > px(300.),
        "Miller chain never exceeded its viewport"
    );
    let before = scroll.offset();
    zoom::scroll(
        handle,
        viewport.center(),
        ScrollDelta::Pixels(point(px(90.), px(120.))),
        false,
        cx,
    )?;
    ensure!(
        scroll.offset() == before,
        "scrolling Miller content leaked into the horizontal container"
    );
    let track = point(viewport.center().x, viewport.bottom() - px(5.));
    zoom::scroll(
        handle,
        track,
        ScrollDelta::Pixels(point(px(0.), px(10000.))),
        false,
        cx,
    )?;
    polish::frames(handle, cx, 4).await?;
    ensure!(
        scroll.offset().x.abs() < px(1.),
        "Miller scrollbar wheel did not reach its first column"
    );
    zoom::scroll(
        handle,
        track,
        ScrollDelta::Pixels(point(px(-100.), px(0.))),
        false,
        cx,
    )?;
    ensure!(
        scroll.offset().x < px(0.),
        "Miller scrollbar ignored horizontal wheel"
    );
    zoom::scroll(
        handle,
        track,
        ScrollDelta::Lines(point(0., 1000.)),
        false,
        cx,
    )?;
    let start = point(viewport.left() + px(24.), viewport.bottom() - px(5.));
    let end = point(viewport.right() - px(24.), start.y);
    move_pointer(handle, start, cx).await?;
    handle.update(cx, |_, window, _| -> Result<()> {
        let rendered = window.render_to_image()?;
        let scale = window.scale_factor();
        let sample = |position: Point<Pixels>| {
            rendered
                .get_pixel(
                    (f32::from(position.x) * scale) as u32,
                    (f32::from(position.y) * scale) as u32,
                )
                .0
        };
        let thumb = sample(start);
        let adjacent = sample(start - point(px(0.), px(12.)));
        ensure!(
            thumb[..3]
                .iter()
                .zip(&adjacent[..3])
                .any(|(thumb, background)| thumb.abs_diff(*background) >= 8),
            "the horizontal scrollbar thumb is not visibly painted: {thumb:?} / {adjacent:?}"
        );
        Ok(())
    })??;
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
    for step in 1..=8 {
        let position = start + (end - start) * (step as f32 / 8.);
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
    handle.update(cx, |_, window, cx| {
        window.dispatch_event(
            PlatformInput::MouseUp(MouseUpEvent {
                position: end,
                button: MouseButton::Left,
                modifiers: Modifiers::default(),
                click_count: 1,
            }),
            cx,
        );
    })?;
    polish::frames(handle, cx, 4).await?;
    ensure!(
        (scroll.offset().x + scroll.max_offset().x).abs() < px(3.),
        "dragging the Miller scrollbar did not reach the last column: offset={:?}, max={:?}",
        scroll.offset(),
        scroll.max_offset()
    );
    Ok(())
}

async fn miller(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let directory = root.join("miller-scroll");
    let names = ["01", "02", "03", "04", "05", "06"];
    let deepest = names
        .iter()
        .fold(directory.clone(), |path, name| path.join(name));
    std::fs::create_dir_all(&deepest)?;
    std::fs::write(deepest.join("last-column.txt"), b"reachable\n")?;
    go(handle, entity, &directory, cx).await?;
    key(handle, "cmd-3", cx)?;
    for depth in 1..=names.len() {
        key(handle, "home", cx)?;
        key(handle, "cmd-down", cx)?;
        wait(handle, entity, cx, "Miller keyboard expansion", |this| {
            this.tab().panes.len() == depth + 1 && this.tab().pane().loading == LoadState::Ready
        })
        .await?;
    }
    drag_to_end(handle, entity, 0, cx).await?;
    let (pane, viewport) = inspect(handle, entity, cx, |this, _, _| {
        (
            this.tab().pane().id,
            this.tab().browsers[0].columns_scroll.bounds(),
        )
    })?;
    let title = bounds(handle, format!("miller-title-{pane}"))?;
    ensure!(
        title.left() >= viewport.left() && title.right() <= viewport.right() + px(1.),
        "the last Miller title is still outside the visible columns: {title:?} / {viewport:?}"
    );
    row(
        handle,
        entity,
        "last-column.txt",
        Modifiers::default(),
        1,
        cx,
    )?;
    let last = aether_core::Location::Local(deepest.join("last-column.txt"));
    let active = inspect(handle, entity, cx, |this, _, _| {
        let tab = this.tab();
        let selection = &tab.pane().selection;
        (selection.focused.as_ref().map(|key| &key.0) == Some(&last)
            && selection.selected.len() == 1
            && selection.selected.iter().any(|key| key.0 == last))
        .then(|| tab.active_pane())
    })?
    .context("clicking the visible last column must focus and select only that file")?;
    let checkbox = list_columns::check_id(handle, entity, active, Some("last-column.txt"), cx)?;
    click(handle, checkbox.clone(), cx)?;
    ensure!(
        entity.read_with(cx, |this, _| this.selected().is_empty()),
        "checkbox did not clear the selected file"
    );
    click(handle, checkbox, cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            matches!(this.selected().as_slice(), [entry] if entry.key.0 == last)
        })?,
        "the last column checkbox did not select the focused file"
    );
    polish::capture(handle, "miller-last-column-horizontal-scroll", cx)?;
    completed.push("Miller-keyboard-expansion-visible-scrollbar-drag-and-last-column-click");
    completed.push("Miller-content-wheel-stays-vertical-and-bottom-track-accepts-both-wheel-axes");
    click(handle, "dual-layout", cx)?;
    wait(handle, entity, cx, "dual Miller viewports", |this| {
        this.tab().is_dual()
            && this
                .tab()
                .panes
                .iter()
                .all(|pane| pane.loading == LoadState::Ready)
    })
    .await?;
    click(handle, ("dual-pane-header", 0usize), cx)?;
    let right_offset = inspect(handle, entity, cx, |this, _, _| {
        this.tab().browsers[1].columns_scroll.offset()
    })?;
    drag_to_end(handle, entity, 0, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.tab().browsers[1]
            .columns_scroll
            .offset())?
            == right_offset,
        "dragging one Miller scrollbar moved the opposite browser"
    );
    polish::capture(handle, "miller-dual-horizontal-isolation", cx)?;
    completed.push("Miller-horizontal-scrollbar-keeps-dual-browser-offsets-independent");
    Ok(())
}

fn directory_group_names(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let headers = inspect(handle, entity, cx, |this, _, _| {
        let pane = this.tab().pane();
        pane.grid_layout
            .as_ref()
            .unwrap()
            .rows
            .iter()
            .enumerate()
            .filter_map(|(index, row)| match row {
                GridRow::Header(path) => Some((
                    format!("grid-group-{}-{index}", pane.id),
                    format!("grid-group-name-{}-{index}", pane.id),
                    Path::new(path)
                        .file_name()
                        .unwrap()
                        .to_string_lossy()
                        .into_owned(),
                )),
                GridRow::Items(_) => None,
            })
            .collect::<Vec<_>>()
    })?;
    ensure!(
        headers
            .iter()
            .map(|(_, _, name)| name.as_str())
            .collect::<Vec<_>>()
            == ["archive", "gallery"],
        "directory groups did not expose distinct final folder names: {headers:?}"
    );
    let viewport = inspect(handle, entity, cx, |this, _, _| {
        *this.pointer.viewport.borrow()
    })?;
    let tree = handle
        .update(cx, |_, window, _| window.debug_a11y_tree_json())?
        .context("grid-media requires GPUI_A11Y_ACTIVE=1")?;
    let tree: serde_json::Value = serde_json::from_str(&tree)?;
    let nodes = tree["nodes"].as_object().context("grid AX nodes")?;
    for (header_id, name_id, expected) in headers {
        ensure!(
            nodes.values().any(|node| {
                node["aria"]["role"] == "Label" && node["aria"]["label"] == expected
            }),
            "the directory group label hides its final folder name: {name_id}"
        );
        let header = bounds(handle, header_id)?;
        let name = bounds(handle, name_id.clone())?;
        ensure!(
            name.left() >= header.left()
                && name.right() <= header.right()
                && name.left() >= viewport.left()
                && name.right() <= viewport.right()
                && name.top() >= viewport.top()
                && name.bottom() <= viewport.bottom()
                && name.size.width >= px(40.),
            "the directory name is clipped: {name_id}, name={name:?}, header={header:?}, viewport={viewport:?}"
        );
    }
    Ok(())
}

fn toolbar_geometry(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<()> {
    draw(handle, cx)?;
    let ids = [
        "quick-jump",
        "toolbar-ai-assistant",
        "file-trays",
        "transfer-manager",
        "plugin-commands",
        "sort",
        "preview-toggle",
        "quick-new-tab",
        "more-actions",
        "dual-layout",
    ]
    .into_iter()
    .map(ElementId::from)
    .chain((0usize..3).map(|index| ElementId::from(("view", index))));
    let controls = ids
        .map(|id| Ok((id.clone(), bounds(handle, id)?)))
        .collect::<Result<Vec<_>>>()?;
    let toolbar = bounds(handle, "file-toolbar")?;
    let (window, files) = inspect(handle, entity, cx, |this, window, _| {
        (window.viewport_size(), *this.pointer.viewport.borrow())
    })?;
    ensure!(
        toolbar.left() >= px(0.)
            && toolbar.right() <= window.width
            && toolbar.top() >= px(0.)
            && toolbar.bottom() <= window.height
            && files.top() >= toolbar.bottom() - px(1.)
            && files.size.height >= px(80.),
        "the responsive toolbar escaped the window or covered the file viewport: toolbar={toolbar:?}, files={files:?}, window={window:?}"
    );
    for (index, (id, control)) in controls.iter().enumerate() {
        ensure!(
            control.left() >= toolbar.left()
                && control.right() <= toolbar.right() + px(1.)
                && control.top() >= toolbar.top()
                && control.bottom() <= toolbar.bottom() + px(1.)
                && control.size.width >= px(24.)
                && control.size.height >= px(24.),
            "toolbar control is clipped or too small: {id}, {control:?}, toolbar={toolbar:?}"
        );
        for (other_id, other) in &controls[index + 1..] {
            ensure!(
                control.right() <= other.left() + px(1.)
                    || other.right() <= control.left() + px(1.)
                    || control.bottom() <= other.top() + px(1.)
                    || other.bottom() <= control.top() + px(1.),
                "toolbar controls overlap: {id} {control:?}, {other_id} {other:?}"
            );
        }
    }
    Ok(())
}

async fn responsive_toolbar(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    gallery: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    click(handle, "dual-layout", cx)?;
    key(handle, "cmd-1", cx)?;
    go(handle, entity, gallery, cx).await?;
    row(
        handle,
        entity,
        "blue-landscape.png",
        Modifiers::default(),
        1,
        cx,
    )?;
    let original = inspect(handle, entity, cx, |this, window, _| {
        (
            this.settings.number("fontSize"),
            this.settings.number("fontWeight"),
            this.settings.string("mode").to_owned(),
            window.viewport_size(),
        )
    })?;
    handle.update(cx, |_, window, _| window.resize(size(px(900.), px(600.))))?;
    entity.update(cx, |this, cx| {
        this.settings.set("fontSize", json!(14.)).unwrap();
        this.settings.set("fontWeight", json!(400.)).unwrap();
        this.settings.set("mode", json!("light")).unwrap();
        this.apply_theme(cx);
    });
    polish::frames(handle, cx, 8).await?;
    toolbar_geometry(handle, entity, cx)?;
    polish::capture(handle, "toolbar-narrow-default-type", cx)?;
    entity.update(cx, |this, cx| {
        this.settings.set("fontSize", json!(20.)).unwrap();
        this.settings.set("fontWeight", json!(700.)).unwrap();
        this.apply_theme(cx);
    });
    polish::frames(handle, cx, 8).await?;
    toolbar_geometry(handle, entity, cx)?;
    for (index, mode) in [ViewMode::List, ViewMode::Grid, ViewMode::Columns]
        .into_iter()
        .enumerate()
    {
        click(handle, ("view", index), cx)?;
        polish::frames(handle, cx, 4).await?;
        ensure!(
            inspect(handle, entity, cx, |this, _, _| this.tab().mode())? == mode,
            "narrow large-type view control was unreachable: {mode:?}"
        );
        toolbar_geometry(handle, entity, cx)?;
    }
    click(handle, "dual-layout", cx)?;
    wait(handle, entity, cx, "large-type dual layout", |this| {
        this.tab().is_dual()
            && this
                .tab()
                .panes
                .iter()
                .all(|pane| pane.loading == LoadState::Ready)
    })
    .await?;
    toolbar_geometry(handle, entity, cx)?;
    click(handle, "dual-layout", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| !this.tab().is_dual())?,
        "narrow large-type dual layout toggle did not close the second browser"
    );
    click(handle, ("view", 0usize), cx)?;
    row(
        handle,
        entity,
        "blue-landscape.png",
        Modifiers::default(),
        1,
        cx,
    )?;
    click(handle, "preview-toggle", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.show_preview)?,
        "narrow large-type preview toggle was unreachable"
    );
    polish::frames(handle, cx, 8).await?;
    toolbar_geometry(handle, entity, cx)?;
    polish::capture(handle, "toolbar-narrow-large-type-20-700", cx)?;
    click(handle, "preview-toggle", cx)?;
    click(handle, "quick-jump", cx)?;
    wait(handle, entity, cx, "large-type quick jump", |this| {
        this.dialog == Some(Dialog::QuickJump)
    })
    .await?;
    key(handle, "escape", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.dialog.is_none())?,
        "large-type quick jump could not be dismissed"
    );
    click(handle, "more-actions", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.more_menu)?,
        "the last wrapped action was visible but not clickable"
    );
    key(handle, "escape", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| !this.more_menu)?,
        "large-type action menu could not be dismissed"
    );
    entity.update(cx, |this, cx| {
        this.settings.set("fontSize", json!(original.0)).unwrap();
        this.settings.set("fontWeight", json!(original.1)).unwrap();
        this.settings.set("mode", json!(original.2)).unwrap();
        this.apply_theme(cx);
    });
    handle.update(cx, |_, window, _| window.resize(original.3))?;
    polish::frames(handle, cx, 4).await?;
    completed.push("narrow-default-and-large-type-toolbars-keep-all-actions-visible-and-view-dual-preview-quick-jump-menus-operable");
    Ok(())
}

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "grid media fixture", |this| {
        this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    let media_root = root.join("grid-media");
    let gallery = media_root.join("gallery");
    let first = install_media(&gallery)?;
    let second = install_media(&media_root.join("archive"))?;
    handle.update(cx, |_, window, _| window.resize(size(px(1200.), px(850.))))?;
    go(handle, entity, &gallery, cx).await?;
    key(handle, "cmd-2", cx)?;
    wait_media(handle, entity, 0, &first, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.selected().is_empty())?,
        "image loading required a selected card"
    );
    entity.update(cx, |this, cx| this.set_setting("mode", "light".into(), cx));
    polish::frames(handle, cx, 8).await?;
    wait_media(handle, entity, 0, &first, cx).await?;
    polish::capture(handle, "grid-media-light-unselected", cx)?;
    completed
        .push("all-visible-landscape-portrait-and-square-images-fill-the-card-before-selection");
    row(
        handle,
        entity,
        "blue-landscape.png",
        Modifiers::default(),
        1,
        cx,
    )?;
    key(handle, "home", cx)?;
    key(handle, "right", cx)?;
    key(handle, "shift-right", cx)?;
    let focused = inspect(handle, entity, cx, |this, _, _| {
        this.tab().pane().selection.focused.clone()
    })?;
    key(handle, "+", cx)?;
    wait_media(handle, entity, 0, &first, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            this.selected().len() == 2 && this.tab().pane().selection.focused == focused
        })?,
        "large image cards lost keyboard range selection or their zoom anchor"
    );
    let checkbox = inspect(handle, entity, cx, |this, _, _| {
        format!(
            "file-check-{}-{}",
            this.tab().pane().id,
            aether_core::Location::Local(first[0].0.clone()).stable_key()
        )
    })?;
    click(handle, checkbox, cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.selected().len())? == 3,
        "image card checkbox did not add the unselected image"
    );
    entity.update(cx, |this, cx| this.set_setting("mode", "dark".into(), cx));
    polish::frames(handle, cx, 8).await?;
    wait_media(handle, entity, 0, &first, cx).await?;
    polish::capture(handle, "grid-media-dark-selection", cx)?;
    key(handle, "-", cx)?;
    completed.push("large-image-cards-preserve-theme-checkboxes-keyboard-range-and-zoom-focus");
    click(handle, "dual-layout", cx)?;
    wait(handle, entity, cx, "dual media directories", |this| {
        this.tab().panes.len() == 2
            && this
                .tab()
                .panes
                .iter()
                .all(|pane| pane.loading == LoadState::Ready)
    })
    .await?;
    wait_media(handle, entity, 0, &first, cx).await?;
    wait_media(handle, entity, 1, &first, cx).await?;
    polish::capture(handle, "grid-media-dual", cx)?;
    click(handle, ("dual-pane-header", 0usize), cx)?;
    click(handle, "dual-layout", cx)?;
    handle.update(cx, |_, window, cx| {
        entity.update(cx, |this, cx| {
            this.toggle_category_filter(Some(Filter::Kind(Kind::Images)), window, cx);
            this.tab_mut()
                .pane_mut()
                .category_scope
                .as_mut()
                .unwrap()
                .root = media_root.clone();
            this.load_active(cx);
        });
    })?;
    wait(handle, entity, cx, "grouped actual images", |this| {
        this.tab().pane().loading == LoadState::Ready && this.tab().pane().projected.keys.len() == 6
    })
    .await?;
    key(handle, "cmd-2", cx)?;
    let all = first.into_iter().chain(second).collect::<Vec<_>>();
    wait_media(handle, entity, 0, &all, cx).await?;
    polish::frames(handle, cx, 12).await?;
    polish::capture(handle, "grid-directory-groups", cx)?;
    directory_group_names(handle, entity, cx)?;
    let first_card = inspect(handle, entity, cx, |this, _, _| {
        let pane = this.tab().pane();
        this.pointer.rows.borrow()[&(pane.id, pane.projected.keys[0].clone())].center()
    })?;
    pointer(handle, first_card, Modifiers::default(), 1, cx)?;
    key(handle, "home", cx)?;
    key(handle, "down", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            let pane = this.tab().pane();
            pane.grid_layout
                .as_ref()
                .unwrap()
                .rows
                .iter()
                .filter(|row| matches!(row, GridRow::Header(_)))
                .count()
                == 2
                && pane.selection.focused.as_ref() == Some(&pane.projected.keys[3])
        })?,
        "large grouped cards lost directory headers or skipped the next group's first image"
    );
    polish::capture(handle, "grid-media-directory-groups", cx)?;
    completed.push("large-images-remain-visible-in-dual-and-directory-grouped-grids");
    miller(handle, entity, root, completed, cx).await?;
    responsive_toolbar(handle, entity, &gallery, completed, cx).await
}
