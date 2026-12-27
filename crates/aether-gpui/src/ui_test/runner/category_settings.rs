use super::*;

fn bounds(handle: AnyWindowHandle, id: impl Into<ElementId>) -> Option<Bounds<Pixels>> {
    super::super::BOUNDS.with(|all| all.borrow().get(&(handle.window_id(), id.into())).copied())
}

fn reveal_sidebar(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    id: &'static str,
    cx: &mut AsyncApp,
) -> Result<()> {
    draw(handle, cx)?;
    let scroll = inspect(handle, entity, cx, |this, _, _| {
        this.sidebar_scroll_for_test()
    })?;
    let target = bounds(handle, id).context("category has no layout bounds")?;
    let offset = scroll.offset().y - (target.center().y - scroll.bounds().center().y);
    scroll.set_offset(point(px(0.), offset.min(px(0.))));
    draw(handle, cx)
}

pub(super) fn reveal_setting(
    handle: AnyWindowHandle,
    section: usize,
    id: impl Into<ElementId>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let id = id.into();
    draw(handle, cx)?;
    let scroll = super::super::SETTINGS_SCROLLS
        .with(|all| all.borrow().get(&(handle.window_id(), section)).cloned())
        .context("settings did not register its rendered scroll handle")?;
    let target =
        bounds(handle, id.clone()).with_context(|| format!("{id} has no layout bounds"))?;
    let offset = scroll.offset().y - (target.top() - scroll.bounds().top() - px(12.));
    scroll.set_offset(point(px(0.), offset.min(px(0.))));
    draw(handle, cx)
}

pub(super) async fn select_section(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    section: usize,
    cx: &mut AsyncApp,
) -> Result<()> {
    for _ in 0..8 {
        draw(handle, cx)?;
        let nav = bounds(handle, "settings-navigation").context("settings navigation missing")?;
        let target =
            bounds(handle, ("settings-section", section)).context("settings category missing")?;
        if target.top() >= nav.top() && target.bottom() <= nav.bottom() {
            click(handle, ("settings-section", section), cx)?;
            wait(handle, entity, cx, "settings category selected", |this| {
                this.settings_section == section
            })
            .await?;
            return Ok(());
        }
        let delta = if target.top() < nav.top() {
            200.
        } else {
            -200.
        };
        zoom::scroll(
            handle,
            nav.center(),
            ScrollDelta::Pixels(point(px(0.), px(delta))),
            false,
            cx,
        )?;
        polish::frames(handle, cx, 2).await?;
    }
    anyhow::bail!("settings category {section} could not be revealed")
}

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    global_types::run(handle, entity, root, completed, cx).await?;
    let directory = root.join("global-types/first");

    handle.update(cx, |_, window, _| window.resize(size(px(900.), px(600.))))?;
    for id in [
        "expand-family-documents",
        "expand-family-creative",
        "expand-family-archives",
    ] {
        reveal_sidebar(handle, entity, id, cx)?;
        click(handle, id, cx)?;
    }
    reveal_sidebar(handle, entity, "expand-family-documents", cx)?;
    click(handle, "expand-family-documents", cx)?;
    click(handle, "expand-family-documents", cx)?;
    for _ in 0..17 {
        key(handle, "down", cx)?;
    }
    polish::frames(handle, cx, 3).await?;
    let sidebar = inspect(handle, entity, cx, |this, _, _| {
        this.sidebar_scroll_for_test()
    })?;
    let focused_row =
        bounds(handle, "kind-applications").context("keyboard target was not rendered")?;
    ensure!(
        focused_row.top() >= sidebar.bounds().top()
            && focused_row.bottom() <= sidebar.bounds().bottom(),
        "keyboard moved into an offscreen category without revealing it: {focused_row:?} / {:?}",
        sidebar.bounds()
    );
    completed.push("keyboard-reveals-offscreen-subtypes-in-expanded-narrow-sidebar");
    handle.update(cx, |_, window, _| window.resize(size(px(1200.), px(800.))))?;

    click(handle, "settings", cx)?;
    polish::frames(handle, cx, 8).await?;
    ensure!(
        !settings_position::present(handle, "settings-quick-access", cx)?,
        "fresh profile contains default quick access"
    );
    polish::capture(handle, "settings-before-visits", cx)?;
    let revision = entity.read_with(cx, |this, _| this.settings.revision);
    for _ in 0..2 {
        for section in [1, 2, 3, 0] {
            select_section(handle, entity, section, cx).await?;
        }
        ensure!(
            !settings_position::present(handle, "settings-quick-access", cx)?,
            "navigation shifted during a settings session"
        );
        click(handle, "settings-back-to-files", cx)?;
        click(handle, "settings", cx)?;
        polish::frames(handle, cx, 8).await?;
    }
    ensure!(
        entity.read_with(cx, |this, _| this.settings.revision == revision),
        "visits changed preferences"
    );
    polish::capture(handle, "settings-after-visits", cx)?;
    let page = bounds(handle, "settings-page").context("settings page missing")?;
    let nav = bounds(handle, "settings-navigation").context("settings nav missing")?;
    let left = bounds(handle, ("settings-quick", 2usize)).context("missing quick tools")?;
    let right = bounds(handle, ("settings-quick", 1usize)).context("missing quick files")?;
    let above = bounds(handle, ("settings-quick", 0usize)).context("missing quick appearance")?;
    ensure!(
        left.right() <= right.left()
            && left.size == right.size
            && left.bottom() <= nav.top()
            && above.bottom() <= left.top()
            && above.size == left.size,
        "quick access cells overlap: {left:?}, {right:?}"
    );
    click(handle, ("settings-quick", 2usize), cx)?;
    ensure!(entity.read_with(cx, |this, _| this.settings_section == 2));
    click(handle, ("settings-quick", 0usize), cx)?;
    completed.push("quick-access-starts-empty-and-repeated-visits-create-stable-equal-cells");
    let viewport = handle.update(cx, |_, window, _| window.viewport_size())?;
    ensure!(
        page.size.width > viewport.width - px(40.) && nav.size.width <= px(212.),
        "settings kept duplicate file navigation: {page:?} / {nav:?}"
    );
    for mode in ["dark", "light"] {
        entity.update(cx, |this, cx| this.set_setting("mode", mode.into(), cx));
        wait(handle, entity, cx, "theme save", |this| {
            !this.settings_dirty && !this.settings_saving
        })
        .await?;
        polish::frames(handle, cx, 24).await?;
        for (section, label) in [(0, "appearance"), (1, "files"), (2, "features")] {
            click(handle, ("settings-section", section), cx)?;
            let card = if section == 0 {
                "settings-card-mode"
            } else if section == 1 {
                "settings-card-browsing"
            } else {
                "settings-card-features"
            };
            super::super::SETTINGS_SCROLLS.with(|all| {
                if let Some(scroll) = all.borrow().get(&(handle.window_id(), section)) {
                    scroll.set_offset(Point::default());
                }
            });
            for (width, height) in [(1200., 800.), (900., 600.)] {
                handle.update(cx, |_, window, _| {
                    window.resize(size(px(width), px(height)))
                })?;
                polish::frames(handle, cx, 3).await?;
                let group = bounds(handle, card).context("settings card missing")?;
                let viewport = handle.update(cx, |_, window, _| window.viewport_size())?;
                ensure!(
                    group.left() >= nav.right() && group.right() <= viewport.width,
                    "{label} card overflow at {width}: {group:?}"
                );
                polish::capture(
                    handle,
                    &format!("settings-{mode}-{label}-{}", width as i32),
                    cx,
                )?;
            }
            handle.update(cx, |_, window, _| window.resize(size(px(1200.), px(800.))))?;
        }
    }
    completed.push("settings-single-navigation-and-layered-appearance-files-features-fit-light-dark-wide-narrow");

    click(handle, ("settings-section", 0usize), cx)?;
    reveal_setting(handle, 0, "settings-advanced-colors-toggle", cx)?;
    click(handle, "settings-advanced-colors-toggle", cx)?;
    polish::capture(handle, "settings-advanced-colors", cx)?;
    ensure!(
        bounds(handle, "settings-advanced-colors").is_some(),
        "advanced color controls were removed"
    );
    click(handle, "settings-advanced-colors-toggle", cx)?;
    reveal_setting(handle, 0, "settings-card-layout", cx)?;
    polish::capture(handle, "settings-layout", cx)?;
    click(handle, "settings-back-to-files", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.page == Page::Files
            && this.local_directory().as_deref()
                == Some(directory.as_path()))?,
        "back-to-files lost the browsing session"
    );
    completed.push("advanced-colors-remain-accessible-and-back-to-files-preserves-session");
    Ok(())
}

pub(super) async fn reload(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    click(handle, "settings", cx)?;
    polish::frames(handle, cx, 8).await?;
    for index in 0..4usize {
        ensure!(
            settings_position::present(handle, ("settings-quick", index), cx)?,
            "missing frequent setting {index} on restart"
        );
    }
    click(handle, ("settings-quick", 3usize), cx)?;
    ensure!(entity.read_with(cx, |this, _| this.settings_section == 3));
    completed.push("frequent-settings-survive-restart");
    Ok(())
}
