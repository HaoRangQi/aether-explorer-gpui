use super::*;
use crate::state::categories::{Family, Filter, Kind};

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

async fn ready(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    count: usize,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "filtered projection", |this| {
        this.tab().pane().loading == LoadState::Ready
            && this.tab().pane().projected.indices.len() == count
    })
    .await
}

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "category fixture", |this| {
        this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    let directory = root.join("types");
    std::fs::create_dir_all(directory.join("Folder"))?;
    std::fs::create_dir(directory.join("Aether.app"))?;
    std::fs::write(directory.join("Folder/child.txt"), "child")?;
    for name in [
        "portrait.JPG",
        "mockup.png",
        "film.mov",
        "sound.mp3",
        "notes.txt",
        "report.docx",
        "budget.xlsx",
        "slides.key",
        "book.epub",
        "read.pdf",
        "art.psd",
        "scene.glb",
        "main.rs",
        "font.woff2",
        "database.sqlite3",
        "archive.tar.gz",
        "disk.dmg",
        "unknown.opaque",
    ] {
        std::fs::write(directory.join(name), "category fixture")?;
    }
    go(handle, entity, &directory, cx).await?;
    ready(handle, entity, 20, cx).await?;
    let initial = inspect(handle, entity, cx, |this, _, _| {
        this.tab().pane().projected.category_counts.clone()
    })?;
    ensure!(
        initial.total() == 20 && initial.count(Filter::Family(Family::Media)) == 4,
        "category scope counts are wrong: {initial:?}"
    );
    key(handle, "down", cx)?;
    click(handle, ("sidebar-section", 1usize), cx)?;
    reveal_sidebar(handle, entity, "family-media", cx)?;
    click(handle, "family-media", cx)?;
    ready(handle, entity, 4, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.selected().is_empty())?,
        "type filter retained hidden operation targets"
    );
    click(handle, "expand-family-media", cx)?;
    reveal_sidebar(handle, entity, "kind-images", cx)?;
    click(handle, "kind-images", cx)?;
    ready(handle, entity, 2, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .tab()
            .pane()
            .category_filter
            == Some(Filter::Kind(Kind::Images)))?,
        "expansion selected a different type"
    );
    polish::frames(handle, cx, 18).await?;
    polish::capture(handle, "categories-images", cx)?;
    completed.push("parent-and-child-type-filters-use-real-counts-and-clear-hidden-selection");

    key(handle, "cmd-f", cx)?;
    text(handle, "portrait", cx)?;
    ready(handle, entity, 1, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .tab()
            .pane()
            .projected
            .category_counts
            == initial)?,
        "badges shrank to their own active filter"
    );
    key(handle, "cmd-a", cx)?;
    text(handle, "no-such-file", cx)?;
    ready(handle, entity, 0, cx).await?;
    polish::capture(handle, "categories-empty-search", cx)?;
    key(handle, "cmd-a", cx)?;
    key(handle, "backspace", cx)?;
    ready(handle, entity, 2, cx).await?;
    click(handle, "clear-category-filter", cx)?;
    ready(handle, entity, 20, cx).await?;
    completed.push("search-intersects-types-with-stable-counts-explanatory-empty-state-and-clear");

    click(handle, "kind-images", cx)?;
    ready(handle, entity, 2, cx).await?;
    std::fs::write(directory.join("fresh.AVIF"), "fresh")?;
    key(handle, "cmd-r", cx)?;
    ready(handle, entity, 3, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .tab()
            .pane()
            .category_filter
            == Some(Filter::Kind(Kind::Images)))?,
        "refresh reset the type filter"
    );
    click(handle, "kind-images", cx)?;
    ready(handle, entity, 21, cx).await?;
    let request = handle.update(cx, |_, window, cx| {
        entity.update(cx, |this, cx| {
            let mut late = this
                .tab()
                .pane()
                .entries
                .iter()
                .find(|entry| entry.display_name == "portrait.JPG")
                .unwrap()
                .clone();
            late.path = directory.join("streamed.JPG");
            late.name = "streamed.JPG".into();
            late.display_name = "streamed.JPG".into();
            late.key = aether_core::EntryKey(aether_core::Location::Local(late.path.clone()));
            late.identity = None;
            let tab_id = this.tab().id;
            let request = this.tab_mut().pane_mut().begin(tab_id);
            this.toggle_category_filter(Some(Filter::Kind(Kind::Images)), window, cx);
            // Both events run before the old snapshot can commit on the main thread.
            this.directory_event_for_test(
                aether_core::DirectoryEvent::Batch {
                    request,
                    entries: vec![late],
                },
                cx,
            );
            request
        })
    })?;
    wait(
        handle,
        entity,
        cx,
        "earlier matching files survive a streaming batch",
        |this| {
            this.tab().pane().loading == LoadState::Loading
                && this.tab().pane().projected.indices.len() == 4
        },
    )
    .await?;
    entity.update(cx, |this, cx| {
        this.directory_event_for_test(
            aether_core::DirectoryEvent::Finished {
                request,
                total: 22,
                warnings: vec![],
            },
            cx,
        )
    });
    ready(handle, entity, 4, cx).await?;
    entity.update(cx, |this, cx| this.load_active(cx));
    ready(handle, entity, 3, cx).await?;
    click(handle, "clear-category-filter", cx)?;
    ready(handle, entity, 21, cx).await?;
    completed.push("inflight-type-projection-retries-current-snapshot-before-stream-finishes");
    go(handle, entity, &directory.join("Folder"), cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .tab()
            .pane()
            .category_filter
            .is_none())?,
        "navigation inherited a filter"
    );
    completed.push("refresh-updates-counts-with-filter-preserved-and-navigation-resets-it");

    go(handle, entity, &directory, cx).await?;
    key(handle, "cmd-2", cx)?;
    reveal_sidebar(handle, entity, "family-media", cx)?;
    click(handle, "family-media", cx)?;
    ready(handle, entity, 5, cx).await?;
    polish::frames(handle, cx, 18).await?;
    polish::capture(handle, "categories-grid", cx)?;
    click(handle, "clear-category-filter", cx)?;
    ready(handle, entity, 21, cx).await?;
    key(handle, "cmd-3", cx)?;
    reveal_sidebar(handle, entity, "family-other", cx)?;
    click(handle, "family-other", cx)?;
    ready(handle, entity, 2, cx).await?;
    row(handle, entity, "Folder", Modifiers::default(), 2, cx)?;
    ready(handle, entity, 1, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.tab().panes.len() == 2
            && this.tab().panes[0].category_filter.is_some()
            && this.tab().pane().category_filter.is_none())?,
        "Miller columns leaked a parent type filter into the child"
    );
    completed.push("grid-and-miller-keep-per-pane-filter-and-new-column-browses-normally");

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
    let page = bounds(handle, "settings-page").context("settings page missing")?;
    let nav = bounds(handle, "settings-navigation").context("settings nav missing")?;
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
                == Some(directory.join("Folder").as_path()))?,
        "back-to-files lost the browsing session"
    );
    completed.push("advanced-colors-remain-accessible-and-back-to-files-preserves-session");
    Ok(())
}
