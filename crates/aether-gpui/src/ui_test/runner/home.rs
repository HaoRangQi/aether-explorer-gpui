use super::*;
use aether_core::{CollectionId, Location, TagId};
use gpui_kit_material::{color::ColorRole, theme::color};

async fn frames(handle: AnyWindowHandle, cx: &mut AsyncApp) -> Result<()> {
    polish::frames(handle, cx, 24).await
}

async fn home_ready(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "Home data", |this| {
        this.page == Page::Home && !this.home.loading && !this.home.busy && !this.storage_loading
    })
    .await?;
    frames(handle, cx).await
}

fn recent_index(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    location: &Location,
    cx: &mut AsyncApp,
) -> Result<usize> {
    inspect(handle, entity, cx, |this, _, _| {
        this.home
            .recents
            .iter()
            .position(|item| &item.record.location == location)
    })?
    .with_context(|| format!("Home is missing recent {location:?}"))
}

async fn opened_files(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    use aether_platform::workspace;
    let store = inspect(handle, entity, cx, |this, _, _| this.services.store.clone())?;
    go(handle, entity, root, cx).await?;
    store.clear_recents()?;
    workspace::testing::capture_open();
    let alpha = Location::Local(root.join("alpha.txt"));
    let beta = Location::Local(root.join("beta.txt"));
    row(handle, entity, "alpha.txt", Modifiers::default(), 2, cx)?;
    wait(handle, entity, cx, "double-clicked file in recents", |_| {
        store.recents().is_ok_and(|items| items == [alpha.clone()])
    })
    .await?;
    let alpha_check = list_columns::check_id(handle, entity, 0, Some("alpha.txt"), cx)?;
    list_columns::checkbox_state(handle, &alpha_check, "False", cx)?;
    let checkbox = list_columns::check_id(handle, entity, 0, Some("beta.txt"), cx)?;
    click(handle, checkbox, cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, window, _| {
            this.file_shortcuts_allowed(window)
                && matches!(this.selected().as_slice(), [entry] if entry.key.0 == beta)
        })?,
        "checking beta.txt did not prepare the file selection for Enter"
    );
    key(handle, "enter", cx)?;
    wait(
        handle,
        entity,
        cx,
        "keyboard-opened file in recents",
        |_| {
            store
                .recents()
                .is_ok_and(|items| items == [beta.clone(), alpha.clone()])
        },
    )
    .await?;
    row(handle, entity, "alpha.txt", Modifiers::default(), 2, cx)?;
    wait(
        handle,
        entity,
        cx,
        "reopened file moves to front without duplication",
        |_| {
            store
                .recents()
                .is_ok_and(|items| items == [alpha.clone(), beta.clone()])
        },
    )
    .await?;
    ensure!(
        workspace::testing::open_launches()
            == [
                root.join("alpha.txt"),
                root.join("beta.txt"),
                root.join("alpha.txt")
            ],
        "default open dispatched the wrong files"
    );
    click(handle, "sidebar-home", cx)?;
    home_ready(handle, entity, cx).await?;
    let index = recent_index(handle, entity, &beta, cx)?;
    click(handle, ("home-recent-open", index), cx)?;
    wait(
        handle,
        entity,
        cx,
        "file reopened from Home updates recents",
        |_| {
            workspace::testing::open_launches().len() == 4
                && store
                    .recents()
                    .is_ok_and(|items| items == [beta.clone(), alpha.clone()])
        },
    )
    .await?;
    home_ready(handle, entity, cx).await?;
    ensure!(
        recent_index(handle, entity, &beta, cx)? == 0
            && store
                .recent_entries()?
                .iter()
                .all(|item| item.opened_at_ms.is_some())
            && std::fs::read(root.join("alpha.txt"))? == b"alpha fixture\n"
            && std::fs::read(root.join("beta.txt"))? == b"beta fixture\n",
        "opening files lost recency, timestamps or original data"
    );
    workspace::testing::stop_open_capture();
    completed
        .push("double-click-enter-and-home-file-open-record-timestamps-deduplicate-and-refresh");
    go(handle, entity, root, cx).await
}

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "Home fixture", |this| {
        this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    native_experience::window_activation(handle, true, "Home file keyboard open", cx).await?;
    let directory = root.join("home-recent-directory");
    let file =
        root.join("home-recent-中文-document-with-a-long-name-that-must-stay-on-one-line.txt");
    let offline = root.join("home-offline-record.txt");
    std::fs::create_dir(&directory)?;
    std::fs::write(directory.join("kept-child.txt"), b"keep directory content")?;
    std::fs::write(&file, b"keep recent file content")?;
    let folder_location = Location::Local(directory.clone());
    let file_location = Location::Local(file.clone());
    let offline_location = Location::Local(offline);
    let store = inspect(handle, entity, cx, |this, _, _| this.services.store.clone())?;
    opened_files(handle, entity, root, completed, cx).await?;
    store.clear_recents()?;
    store.set_directory_preference(
        &directory,
        Some(aether_core::storage::DirectoryPreference::Pinned),
    )?;
    store.assign_tags(&folder_location, &["tag-red".into()])?;
    store.assign_tags(&file_location, &["tag-blue".into()])?;
    store.assign_tags(&offline_location, &["project-home".into()])?;
    store.set_favorite(&file_location, true)?;
    for location in [&folder_location, &file_location, &offline_location] {
        store.record_recent(location)?;
    }
    handle.update(cx, |_, window, cx| {
        window.resize(size(px(1200.), px(800.)));
        entity.update(cx, |this, _| {
            this.settings.set("language", json!("zh")).unwrap();
            this.settings.set("accentColor", json!("#78D7C1")).unwrap();
            this.settings.remember_theme_binding(false, None).unwrap();
        });
    })?;
    click(handle, "sidebar-home", cx)?;
    home_ready(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.home.recents.len()
            == 3
            && this.home.error.is_none())?,
        "Home failed to load the full recent inventory including an unavailable item"
    );
    let read_ax = |cx: &mut AsyncApp| {
        handle
            .update(cx, |_, window, _| window.debug_a11y_tree_json())?
            .context("Home AX tree")
    };
    ensure!(
        read_ax(cx)?.contains("home-recent-directory · 统计项目"),
        "expected pinned shortcut before counting"
    );
    click(handle, ("home-count", 0usize), cx)?;
    frames(handle, cx).await?;
    ensure!(
        read_ax(cx)?.contains("home-recent-directory · 1 项"),
        "pinned folder count did not update"
    );
    completed.push("home-counts-only-the-requested-fixture-folder");
    let original_volumes = inspect(handle, entity, cx, |this, _, _| this.volumes.clone())?;
    if original_volumes.len() < 3 {
        let template = original_volumes
            .first()
            .cloned()
            .context("Home layout needs at least one host drive as a fixture")?;
        let mut fixtures = original_volumes.clone();
        while fixtures.len() < 3 {
            let mut fixture = template.clone();
            fixture.name = format!("Aether layout fixture {}", fixtures.len() + 1);
            fixture.path = root.join(format!("home-layout-volume-{}", fixtures.len() + 1));
            fixture.is_root = false;
            fixture.can_eject = false;
            fixture.eject_uuid = None;
            fixtures.push(fixture);
        }
        entity.update(cx, |this, cx| {
            this.volumes = fixtures;
            cx.notify();
        });
        frames(handle, cx).await?;
    }
    for (width, mode) in [
        (1200., "light"),
        (900., "light"),
        (1200., "dark"),
        (900., "dark"),
    ] {
        handle.update(cx, |_, window, cx| {
            window.resize(size(px(width), px(800.)));
            entity.update(cx, |this, cx| {
                this.settings.set("mode", json!(mode)).unwrap();
                this.apply_theme(cx);
            });
        })?;
        frames(handle, cx).await?;
        let tags = theme_menus::bounds(handle, "home-tags")?;
        let drives = theme_menus::bounds(handle, "home-drives")?;
        let recents = theme_menus::bounds(handle, "home-recents")?;
        ensure!(
            recents.bottom() <= tags.top() && tags.bottom() <= drives.top(),
            "Home must put recent work before tags and drives"
        );
        let first = theme_menus::bounds(handle, ("home-tag", 0usize))?;
        let settings = theme_menus::bounds(handle, "settings")?;
        let tab = theme_menus::bounds(handle, ("tab", 0usize))?;
        for (at, role, label) in [
            (
                point(first.right() - px(17.), first.center().y),
                ColorRole::SURFACE_CONTAINER_LOW,
                "neutral tag tile",
            ),
            (
                point(settings.left() + px(26.), settings.center().y),
                ColorRole::SURFACE_CONTAINER_HIGHEST,
                "neutral tonal Settings button",
            ),
        ] {
            theme_menus::paint_matches(handle, at, color(role), label, cx)?;
        }
        theme_menus::paint_matches(
            handle,
            point(tab.center().x, tab.center().y - px(12.)),
            crate::theme::tokens().selected_bg,
            "active tab uses the selected color",
            cx,
        )?;
        let second_row = theme_menus::bounds(handle, ("home-tag", 4usize))?;
        ensure!(
            second_row.top() >= first.bottom() + px(4.),
            "color tags did not form two separate rows: first={first:?}, second={second_row:?}"
        );
        for row in [0..4usize, 4..8usize] {
            let first_in_row = theme_menus::bounds(handle, ("home-tag", row.start))?;
            let last_in_row = theme_menus::bounds(handle, ("home-tag", row.end - 1))?;
            ensure!(
                (first_in_row.left() - tags.left()).abs() < px(1.)
                    && last_in_row.right() <= tags.right() + px(1.),
                "tag row escapes the section: first={first_in_row:?}, last={last_in_row:?}, section={tags:?}"
            );
            let mut previous_right = tags.left();
            for index in row {
                let tag = theme_menus::bounds(handle, ("home-tag", index))?;
                let aligned = theme_menus::bounds(handle, ("home-tag", index % 4))?;
                ensure!(
                    (tag.top() - first_in_row.top()).abs() < px(1.)
                        && (tag.size.width - first.size.width).abs() < px(1.)
                        && (tag.size.height - first.size.height).abs() < px(1.)
                        && (tag.left() - aligned.left()).abs() < px(1.)
                        && (tag.right() - aligned.right()).abs() < px(1.)
                        && tag.left() >= previous_right
                        && tag.bottom() <= tags.bottom()
                        && (tag.size.height - px(48.)).abs() < px(1.)
                        && tag.size.width <= px(160.),
                    "color tag tiles must stay compact, equal size and aligned across rows: tile={tag:?}, first={first:?}, column={aligned:?}"
                );
                previous_right = tag.right();
            }
        }
        ensure!(
            (theme_menus::bounds(handle, ("home-tag", 3usize))?.right() - tags.right()).abs()
                < px(1.),
            "four tag columns do not fill the available width"
        );
        ensure!(
            theme_menus::bounds(handle, ("home-recent-row", 0usize))?
                .size
                .height
                <= px(44.),
            "recent name and trailing path must fit a compact single-line row"
        );
        for index in 0..3usize {
            let row = theme_menus::bounds(handle, ("home-recent-row", index))?;
            let open = theme_menus::bounds(handle, ("home-recent-open", index))?;
            let name = theme_menus::bounds(handle, ("home-recent-name", index))?;
            let path = theme_menus::bounds(handle, ("home-recent-path", index))?;
            let time = theme_menus::bounds(handle, ("home-recent-time", index))?;
            ensure!(
                row.right() <= recents.right()
                    && name.left() >= open.left()
                    && path.left() - name.right() >= px(31.)
                    && (name.center().y - path.center().y).abs() < px(1.)
                    && path.size.width > px(0.)
                    && path.right() <= open.right()
                    && open.right() <= time.left()
                    && time.right() <= row.right(),
                "recent name and path lost their 32dp separation or overflowed: row={row:?}, name={name:?}, path={path:?}, open={open:?}, time={time:?}, section={recents:?}"
            );
        }
        let unavailable = recent_index(handle, entity, &offline_location, cx)?;
        let unavailable_bounds = theme_menus::bounds(handle, ("home-recent-open", unavailable))?;
        polish::move_pointer(handle, unavailable_bounds.center(), cx)?;
        frames(handle, cx).await?;
        let panel = inspect(handle, entity, cx, |this, _, _| this.panel_background())?;
        theme_menus::paint_matches(
            handle,
            point(
                unavailable_bounds.center().x,
                unavailable_bounds.top() + px(3.),
            ),
            panel,
            "unavailable recent has no highlighted button background",
            cx,
        )?;
        let before = inspect(handle, entity, cx, |this, _, _| {
            this.tab().pane().location.clone()
        })?;
        click(handle, ("home-recent-open", unavailable), cx)?;
        ensure!(
            inspect(handle, entity, cx, |this, _, _| this.page == Page::Home
                && this.tab().pane().location == before)?,
            "unavailable recent accepted activation"
        );
        let volumes = inspect(handle, entity, cx, |this, _, _| this.volumes.len())?;
        ensure!(volumes >= 3, "three-drive fixture was not installed");
        for index in 0..volumes {
            let drive = theme_menus::bounds(handle, ("home-drive", index))?;
            let column = index % 2 * 2;
            let left = theme_menus::bounds(handle, ("home-tag", column))?;
            let right = theme_menus::bounds(handle, ("home-tag", column + 1))?;
            let aligned = if index % 2 == 1 {
                let previous = theme_menus::bounds(handle, ("home-drive", index - 1))?;
                (drive.top() - previous.top()).abs() <= px(1.)
            } else if index >= 2 {
                let above = theme_menus::bounds(handle, ("home-drive", index - 2))?;
                drive.top() >= above.bottom() + px(7.)
            } else {
                true
            };
            ensure!(
                aligned
                    && drive.size.height <= px(128.)
                    && (drive.left() - left.left()).abs() <= px(1.)
                    && (drive.right() - right.right()).abs() <= px(1.)
                    && drive.right() <= drives.right() + px(1.),
                "drive tile must fit two tag columns: {drive:?}, {left:?}, {right:?}"
            );
            if index < 2 {
                theme_menus::paint_matches(
                    handle,
                    point(drive.center().x, drive.top() + px(5.)),
                    color(ColorRole::SURFACE_CONTAINER_LOW),
                    "neutral drive surface",
                    cx,
                )?;
            }
        }
        polish::capture(handle, &format!("home-{mode}-{width:.0}"), cx)?;
    }
    completed
        .push("home-renders-seven-colors-and-all-tags-in-four-aligned-columns-at-900-and-1200");
    completed.push("neutral-tags-settings-and-active-tab-follow-workbench-surfaces");
    completed.push("three-home-drives-wrap-to-two-tag-aligned-columns-without-truncation");
    completed.push("recent-name-and-trailing-long-path-stay-on-one-line-before-the-timestamp");
    completed.push("unavailable-recent-stays-unhighlighted-and-cannot-open-in-light-and-dark");

    handle.update(cx, |_, window, _| window.resize(size(px(900.), px(600.))))?;
    frames(handle, cx).await?;
    let home_page = theme_menus::bounds(handle, "home-page")?;
    let before_scroll = theme_menus::bounds(handle, ("home-drive", 2usize))?;
    let recents = theme_menus::bounds(handle, "home-recents")?;
    let first_recent = theme_menus::bounds(handle, ("home-recent-row", 0usize))?;
    let clear = theme_menus::bounds(handle, "home-clear-recents")?;
    ensure!(
        recents.top() >= home_page.top()
            && first_recent.bottom() <= recents.bottom()
            && recents.bottom() <= home_page.bottom()
            && clear.bottom() < px(560.),
        "compact Home must show recent items before scrolling"
    );
    polish::capture(handle, "home-dark-900x600", cx)?;
    zoom::scroll(
        handle,
        point(home_page.right() - px(8.), home_page.center().y),
        ScrollDelta::Pixels(point(px(0.), px(-600.))),
        false,
        cx,
    )?;
    frames(handle, cx).await?;
    let page = theme_menus::bounds(handle, "home-page")?;
    let last_drive = theme_menus::bounds(handle, ("home-drive", 2usize))?;
    ensure!(
        last_drive.top() < before_scroll.top()
            && last_drive.top() >= page.top()
            && last_drive.bottom() <= page.bottom(),
        "compact Home cannot scroll to the third drive"
    );
    zoom::scroll(
        handle,
        point(page.right() - px(8.), page.center().y),
        ScrollDelta::Pixels(point(px(0.), px(600.))),
        false,
        cx,
    )?;
    completed.push("short-home-scroll-reveals-the-third-drive-and-recent-controls");
    handle.update(cx, |_, window, _| window.resize(size(px(900.), px(800.))))?;
    frames(handle, cx).await?;
    entity.update(cx, |this, cx| {
        this.volumes = original_volumes;
        cx.notify();
    });
    frames(handle, cx).await?;

    let folder_index = recent_index(handle, entity, &folder_location, cx)?;
    let file_index = recent_index(handle, entity, &file_location, cx)?;
    ensure!(
        !plugin_rows::present(handle, "home-remove-recents", cx)?,
        "remove selected is visible without a selection"
    );
    let before_check = theme_menus::bounds(handle, ("home-recent-row", file_index))?;
    click(handle, ("home-recent-check", folder_index), cx)?;
    click(handle, ("home-recent-check", file_index), cx)?;
    frames(handle, cx).await?;
    let selected = theme_menus::bounds(handle, ("home-recent-row", file_index))?;
    ensure!(
        selected == before_check && plugin_rows::present(handle, "home-remove-recents", cx)?,
        "checking a recent moved the row or did not reveal the remove action"
    );
    theme_menus::paint_matches(
        handle,
        point(selected.center().x, selected.top() + px(3.)),
        crate::theme::tokens().selected_bg,
        "checked recent keeps full row selection",
        cx,
    )?;
    polish::capture(handle, "home-dark-multiselect", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.page == Page::Home
            && this.home.selected.len() == 2)?,
        "recent checkbox opened a file or lost the other selection"
    );
    click(handle, "home-remove-recents", cx)?;
    home_ready(handle, entity, cx).await?;
    ensure!(
        store.recents()? == [offline_location.clone()],
        "remove selected changed an unselected record"
    );
    ensure!(
        std::fs::read(&file)? == b"keep recent file content"
            && std::fs::read(directory.join("kept-child.txt"))? == b"keep directory content",
        "remove selected changed original file data"
    );
    ensure!(
        store.favorites()? == [file_location.clone()]
            && store.tags_for(&file_location)? == ["tag-blue"]
            && store.tags_for(&folder_location)? == ["tag-red"],
        "remove recent changed favorites or tags"
    );
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .home
            .selected
            .is_empty()
            && this.home.recents.len() == 1)?,
        "removed rows or checkboxes remained in Home"
    );
    completed.push(
        "home-checkbox-remove-affects-selected-recent-records-only-and-keeps-files-tags-favorites",
    );

    click(handle, "home-clear-recents", cx)?;
    home_ready(handle, entity, cx).await?;
    ensure!(
        store.recents()?.is_empty()
            && inspect(handle, entity, cx, |this, _, _| this
                .home
                .recents
                .is_empty())?,
        "clear recent did not update Store and Home together"
    );
    ensure!(
        std::fs::read(&file)? == b"keep recent file content" && directory.is_dir(),
        "clear recent deleted original files"
    );
    theme_menus::bounds(handle, "home-recents-empty")?;
    for id in [
        "home-select-all",
        "home-remove-recents",
        "home-clear-recents",
    ] {
        ensure!(
            !plugin_rows::present(handle, id, cx)?,
            "empty Home still shows {id}"
        );
    }
    polish::capture(handle, "home-recents-cleared", cx)?;
    completed.push("home-clear-recents-clears-records-and-shows-empty-state-with-files-preserved");

    store.record_recent(&folder_location)?;
    store.record_recent(&file_location)?;
    click(handle, "home-refresh", cx)?;
    home_ready(handle, entity, cx).await?;
    click(handle, "home-select-all", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.home.selected.len()
            == 2)?,
        "select all did not cover all recent rows"
    );
    click(handle, "home-select-all", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .home
            .selected
            .is_empty())?,
        "second select-all click did not clear selection"
    );
    let index = recent_index(handle, entity, &folder_location, cx)?;
    click(handle, ("home-recent-open", index), cx)?;
    wait(
        handle,
        entity,
        cx,
        "Home recent directory navigation",
        |this| {
            this.page == Page::Files
                && this.local_directory().as_deref() == Some(directory.as_path())
                && this.tab().pane().loading == LoadState::Ready
        },
    )
    .await?;
    click(handle, "sidebar-home", cx)?;
    home_ready(handle, entity, cx).await?;
    click(handle, ("home-tag", 0usize), cx)?;
    wait(handle, entity, cx, "Home tag navigation", |this| {
        this.page == Page::Files
            && this.tab().pane().location
                == Location::Collection(CollectionId::Tag(TagId("tag-red".into())))
            && this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .tab()
            .pane()
            .entries
            .iter()
            .any(|entry| entry.path == directory))?,
        "Home color tag did not resolve tagged items"
    );
    completed.push("home-select-all-recent-directory-and-color-tag-actions-work");

    click(handle, "sidebar-home", cx)?;
    home_ready(handle, entity, cx).await?;
    click(handle, ("home-tag", 7usize), cx)?;
    frames(handle, cx).await?;
    click(handle, ("home-custom-tag", 0usize), cx)?;
    wait(handle, entity, cx, "Home custom tag navigation", |this| {
        this.page == Page::Files
            && this.tab().pane().location
                == Location::Collection(CollectionId::Tag(TagId("project-home".into())))
            && this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    completed.push("home-all-tags-opens-existing-custom-tags-without-changing-assignments");

    click(handle, "sidebar-home", cx)?;
    home_ready(handle, entity, cx).await?;
    if let Some(path) = inspect(handle, entity, cx, |this, _, _| {
        this.volumes.first().map(|volume| volume.path.clone())
    })? {
        click(handle, ("home-drive-open", 0usize), cx)?;
        wait(handle, entity, cx, "Home drive navigation", |this| {
            this.page == Page::Files
                && this.local_directory().as_ref() == Some(&path)
                && this.tab().pane().loading == LoadState::Ready
        })
        .await?;
        completed.push("home-drive-opens-the-corresponding-mounted-location");
    }
    click(handle, "sidebar-home", cx)?;
    home_ready(handle, entity, cx).await?;
    let original = inspect(handle, entity, cx, |this, _, _| this.tab().id)?;
    key(handle, "cmd-t", cx)?;
    home_ready(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.tab().home
            && this.tab().id != original)?,
        "new default tab did not open Home"
    );
    key(handle, "cmd-w", cx)?;
    home_ready(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.tab().id == original
            && this.tab().home)?,
        "switching back lost the Home tab"
    );
    key(handle, "cmd-shift-t", cx)?;
    home_ready(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.tab().id != original
            && this.tab().home)?,
        "closed Home tab did not restore as Home"
    );
    go(handle, entity, root, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.page == Page::Files
            && !this.tab().home)?,
        "Home address shortcut did not navigate to Files"
    );
    completed.push("home-default-tab-switch-close-restore-and-address-shortcut-keep-page-state");
    click(handle, "sidebar-home", cx)?;
    home_ready(handle, entity, cx).await
}
