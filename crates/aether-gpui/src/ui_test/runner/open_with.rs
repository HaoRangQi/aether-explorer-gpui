use super::*;
use crate::views::file_actions::FileAction;
use aether_platform::workspace;
use gpui_kit::test::TestQueryExt as _;

fn option_bounds(handle: AnyWindowHandle, id: usize) -> Result<Bounds<Pixels>> {
    super::super::BOUNDS
        .with(|all| {
            all.borrow()
                .get(&(handle.window_id(), ("open-with-option", id).into()))
                .copied()
        })
        .context("Open With application did not render in a cascading column")
}

fn probe_bounds(handle: AnyWindowHandle, id: impl Into<ElementId>) -> Result<Bounds<Pixels>> {
    let id = id.into();
    super::super::BOUNDS
        .with(|all| all.borrow().get(&(handle.window_id(), id)).copied())
        .context("Open With icon/row probe did not render")
}

async fn hover(handle: AnyWindowHandle, id: impl Into<ElementId>, cx: &mut AsyncApp) -> Result<()> {
    let position = probe_bounds(handle, id)?.center();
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
    polish::frames(handle, cx, 15).await
}

pub(super) async fn placement(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    go(handle, entity, root, cx).await?;
    for (mode, width, height, name) in [
        ("dark", 900., 600., "cascade-top-dark-compact"),
        ("light", 1200., 800., "cascade-top-light"),
    ] {
        entity.update(cx, |this, cx| this.set_setting("mode", mode.into(), cx));
        handle.update(cx, |_, window, _| {
            window.resize(size(px(width), px(height)))
        })?;
        polish::frames(handle, cx, 45).await?;
        right_click_file(handle, entity, "beta.txt", cx).await?;
        let owner_id = ("file-menu-action", FileAction::OpenWith as usize);
        let before = probe_bounds(handle, owner_id)?;
        hover(handle, owner_id, cx).await?;
        polish::capture(handle, name, cx)?;
        let after = probe_bounds(handle, owner_id)?;
        ensure!(before == after, "opening the cascade moved the parent menu");
        let indices = inspect(handle, entity, cx, |this, _, _| {
            let apps = &this.open_with_applications;
            apps.iter()
                .position(|app| app.is_default)
                .into_iter()
                .chain(
                    apps.iter()
                        .enumerate()
                        .filter_map(|(i, app)| (!app.is_default).then_some(i)),
                )
                .take(6)
                .collect::<Vec<_>>()
        })?;
        ensure!(
            indices.len() == 6,
            "placement fixture needs six compatible applications"
        );
        for &index in &indices {
            let row = option_bounds(handle, 3000 + index)?;
            ensure!(
                row.top() >= px(8.) && row.bottom() <= px(height - 8.),
                "{mode}: cascade wastes available window height: app {index} at {row:?} in {height}dp window"
            );
        }
        key(handle, "end", cx)?;
        polish::frames(handle, cx, 15).await?;
        let management = option_bounds(handle, FileAction::OpenWith as usize)?;
        ensure!(
            management.top() >= px(8.) && management.bottom() <= px(height - 8.),
            "End did not reveal management inside the window"
        );
        key(handle, "home", cx)?;
        polish::frames(handle, cx, 15).await?;
        workspace::testing::capture_open_with();
        click(handle, ("open-with-option", 3000 + indices[5]), cx)?;
        polish::frames(handle, cx, 15).await?;
        let launches = workspace::testing::open_with_launches();
        workspace::testing::stop_open_with_capture();
        ensure!(
            launches.len() == 1,
            "{mode}: sixth application is laid out but clipped; clicking it did not activate the submenu"
        );
        key(handle, "escape", cx)?;
        key(handle, "escape", cx)?;
        polish::frames(handle, cx, 30).await?;
        right_click_file(handle, entity, "beta.txt", cx).await?;
        hover(handle, owner_id, cx).await?;
        entity.update(cx, |this, cx| {
            this.open_with_applications.truncate(3);
            cx.notify();
        });
        polish::frames(handle, cx, 15).await?;
        polish::capture(handle, &format!("{name}-short-list"), cx)?;
        click(
            handle,
            ("open-with-option", FileAction::OpenWith as usize),
            cx,
        )?;
        ensure!(
            inspect(handle, entity, cx, |this, _, _| this.dialog
                == Some(Dialog::OpenWith))?,
            "short application list clipped its management entry"
        );
        key(handle, "escape", cx)?;
        polish::frames(handle, cx, 30).await?;
    }
    completed.push("cascade-uses-window-height-and-parent-stays-fixed-in-dark-and-light");
    completed.push("cascade-keyboard-end-reveals-last-item-within-window");
    completed.push("short-list-keeps-all-apps-and-management-clickable-without-scrolling");
    Ok(())
}

pub(super) async fn icons(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    go(handle, entity, root, cx).await?;
    row(handle, entity, "alpha.txt", Modifiers::default(), 1, cx)?;
    click(handle, "more-actions", cx)?;
    polish::frames(handle, cx, 15).await?;
    key(handle, "home", cx)?;
    key(handle, "down", cx)?;
    key(handle, "enter", cx)?;
    polish::frames(handle, cx, 15).await?;
    let count = inspect(handle, entity, cx, |this, _, _| {
        this.open_with_applications.len()
    })?;
    ensure!(count > 1, "native fixture needs multiple real apps");
    let native_icons = inspect(handle, entity, cx, |this, _, _| {
        this.open_with_applications
            .iter()
            .take(4)
            .map(|app| workspace::application_icon(&app.path))
            .collect::<aether_core::Result<Vec<_>>>()
    })??;
    for bytes in &native_icons {
        ensure!(
            bytes.starts_with(b"\x89PNG\r\n\x1a\n") && bytes.len() > 24,
            "native icon is not PNG data"
        );
        let width = u32::from_be_bytes(bytes[16..20].try_into()?);
        let height = u32::from_be_bytes(bytes[20..24].try_into()?);
        ensure!(
            (1..=64).contains(&width) && (1..=64).contains(&height),
            "native app icon exceeded its 64px budget"
        );
    }
    ensure!(
        native_icons.windows(2).any(|pair| pair[0] != pair[1]),
        "different apps received the same generic image"
    );
    completed.push("native-application-icons-are-distinct-bounded-pngs");
    for index in 0..count.min(4) {
        let bounds = probe_bounds(handle, ("open-with-app-icon", index))?;
        ensure!(bounds.size.width >= px(18.), "menu app icon is too small");
    }
    polish::capture(handle, "app-icons-submenu", cx)?;
    completed.push("compatible-app-menu-renders-real-application-image-slots");
    key(handle, "end", cx)?;
    key(handle, "enter", cx)?;
    wait(handle, entity, cx, "Open With icon dialog", |this| {
        this.dialog == Some(Dialog::OpenWith)
    })
    .await?;
    polish::frames(handle, cx, 15).await?;
    for index in 0..count.min(4) {
        let icon = probe_bounds(handle, ("open-with-dialog-icon", index))?;
        let row = probe_bounds(handle, ("open-with-row", index))?;
        ensure!(
            icon.size.width >= px(30.) && icon.left() >= row.left() && icon.right() <= row.right(),
            "dialog icon is not inside its application row"
        );
    }
    polish::capture(handle, "app-icons-dialog", cx)?;
    completed.push("management-dialog-renders-app-icons-with-name-path-and-actions");
    entity.update(cx, |this, cx| this.set_setting("mode", "dark".into(), cx));
    handle.update(cx, |_, window, _| window.resize(size(px(900.), px(600.))))?;
    polish::frames(handle, cx, 45).await?;
    let app_row = probe_bounds(handle, ("open-with-row", 0usize))?;
    let image = probe_bounds(handle, ("open-with-dialog-icon", 0usize))?;
    let path = probe_bounds(handle, ("open-with-path", 0usize))?;
    let open = probe_bounds(handle, ("open-with-open", 0usize))?;
    let default = probe_bounds(handle, ("open-with-default", 0usize))?;
    ensure!(
        image.right() < path.left()
            && path.right() <= open.left()
            && open.right() <= default.left()
            && default.right() <= app_row.right(),
        "compact dialog overlaps icons, text or action buttons"
    );
    polish::capture(handle, "app-icons-dialog-dark-compact", cx)?;
    key(handle, "escape", cx)?;
    right_click_file(handle, entity, "alpha.txt", cx).await?;
    hover(
        handle,
        ("file-menu-action", FileAction::OpenWith as usize),
        cx,
    )
    .await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .open_with_menu
            .is_some())?,
        "compact dark context menu did not expand on hover"
    );
    polish::capture(handle, "app-icons-cascade-dark-compact", cx)?;
    key(handle, "escape", cx)?;
    key(handle, "escape", cx)?;
    completed.push("900x600-dark-dialog-and-hover-cascade-fit-without-overlap");
    Ok(())
}

async fn right_click_file(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    name: &str,
    cx: &mut AsyncApp,
) -> Result<()> {
    // A dismissed popup returns focus on its closing animation's final frame.
    polish::frames(handle, cx, 30).await?;
    row(handle, entity, name, Modifiers::default(), 1, cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .selected()
            .first()
            .is_some_and(|entry| entry.display_name == name))?,
        "new file click was not delivered"
    );
    let bounds = inspect(handle, entity, cx, |this, _, _| {
        let entry = this.selected().pop().unwrap();
        this.pointer
            .rows
            .borrow()
            .get(&(this.tab().pane().id, entry.key.clone()))
            .copied()
            .unwrap()
    })?;
    right_click_at(handle, bounds, cx).await
}

pub(super) async fn right_click_at(
    handle: AnyWindowHandle,
    bounds: Bounds<Pixels>,
    cx: &mut AsyncApp,
) -> Result<()> {
    handle.update(cx, |_, window, cx| {
        for down in [true, false] {
            let event = if down {
                PlatformInput::MouseDown(MouseDownEvent {
                    position: bounds.center(),
                    button: MouseButton::Right,
                    modifiers: Modifiers::default(),
                    click_count: 1,
                    first_mouse: false,
                })
            } else {
                PlatformInput::MouseUp(MouseUpEvent {
                    position: bounds.center(),
                    button: MouseButton::Right,
                    modifiers: Modifiers::default(),
                    click_count: 1,
                })
            };
            window.dispatch_event(event, cx);
        }
    })?;
    polish::frames(handle, cx, 15).await?;
    Ok(())
}

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    go(handle, entity, root, cx).await?;
    row(handle, entity, "alpha.txt", Modifiers::default(), 1, cx)?;
    click(handle, "more-actions", cx)?;
    polish::frames(handle, cx, 15).await?;
    hover(
        handle,
        ("file-menu-action", FileAction::OpenWith as usize),
        cx,
    )
    .await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .open_with_menu
            .is_some()
            && this.dialog.is_none())?,
        "moving over Open With must reveal the submenu without clicking"
    );
    let default = inspect(handle, entity, cx, |this, _, _| {
        this.open_with_applications
            .iter()
            .position(|app| app.is_default)
    })?
    .context("no default application")?;
    hover(handle, ("open-with-option", 3000 + default), cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .open_with_menu
            .is_some())?,
        "moving into the submenu collapsed it"
    );
    hover(
        handle,
        ("file-menu-action", FileAction::Rename as usize),
        cx,
    )
    .await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .open_with_menu
            .is_none()
            && this.more_menu
            && this.dialog.is_none())?,
        "hovering a sibling must collapse only the submenu without running the sibling action"
    );
    completed.push(
        "pointer-hover-expands-crosses-cascade-and-sibling-hover-collapses-without-activation",
    );
    let owner = probe_bounds(handle, ("file-menu-action", FileAction::OpenWith as usize))?.center();
    let sibling = probe_bounds(handle, ("file-menu-action", FileAction::Rename as usize))?.center();
    handle.update(cx, |_, window, cx| {
        for position in [owner, sibling] {
            window.dispatch_event(
                PlatformInput::MouseMove(MouseMoveEvent {
                    position,
                    modifiers: Modifiers::default(),
                    pressed_button: None,
                }),
                cx,
            );
        }
    })?;
    polish::frames(handle, cx, 15).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .open_with_menu
            .is_none())?,
        "rapid movement across the owner left a stale submenu open"
    );
    completed.push("rapid-owner-to-sibling-movement-settles-on-the-last-pointer-target");
    key(handle, "home", cx)?;
    key(handle, "down", cx)?;
    key(handle, "enter", cx)?;
    polish::frames(handle, cx, 15).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.dialog.is_none()
            && this.open_with_menu.is_some()
            && !this.open_with_applications.is_empty())?,
        "Open With must cascade to registered apps instead of opening the management dialog"
    );
    let options = inspect(handle, entity, cx, |this, _, _| {
        this.open_with_applications.clone()
    })?;
    ensure!(
        options.iter().filter(|app| app.is_default).count() == 1,
        "LaunchServices default is absent or duplicated"
    );
    let default = options.iter().position(|app| app.is_default).unwrap();
    let first = option_bounds(handle, 3000 + default)?;
    for (index, app) in options
        .iter()
        .enumerate()
        .filter(|(_, app)| !app.is_default)
        .take(4)
    {
        ensure!(
            option_bounds(handle, 3000 + index)?.top() > first.bottom(),
            "{} did not appear below the default tier",
            app.name
        );
    }
    polish::capture(handle, "open-with-toolbar", cx)?;
    completed.push("default-is-first-and-isolated-from-compatible-apps-in-real-cascade");

    key(handle, "left", cx)?;
    polish::frames(handle, cx, 12).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .open_with_menu
            .is_none())?,
        "Left did not collapse the submenu"
    );
    key(handle, "right", cx)?;
    polish::frames(handle, cx, 12).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .open_with_menu
            .is_some())?,
        "Right did not reopen the submenu"
    );
    completed.push("keyboard-left-returns-to-owner-and-right-reopens");

    // Consume the selected native handler without launching a user's editor.
    let store = inspect(handle, entity, cx, |this, _, _| this.services.store.clone())?;
    let alpha = aether_core::Location::Local(root.join("alpha.txt"));
    store.remove_recents(std::slice::from_ref(&alpha))?;
    workspace::testing::capture_open_with();
    click(handle, ("open-with-option", 3000 + default), cx)?;
    wait(handle, entity, cx, "captured default launch", |_| {
        !workspace::testing::open_with_launches().is_empty()
    })
    .await?;
    let launches = workspace::testing::open_with_launches();
    ensure!(
        launches == vec![(vec![root.join("alpha.txt")], options[default].path.clone())],
        "default action opened the wrong file/application: {launches:?}"
    );
    wait(handle, entity, cx, "Open With file in recent items", |_| {
        store.recents().is_ok_and(|items| items.contains(&alpha))
    })
    .await?;
    completed.push("successful-open-with-records-the-opened-file-in-shared-recents");
    ensure!(
        inspect(handle, entity, cx, |this, _, _| !this.more_menu
            && this.open_with_menu.is_none()
            && this.dialog.is_none())?,
        "application activation left a menu or dialog open"
    );
    completed.push("default-application-activation-dispatches-the-current-file-and-closes-menus");

    right_click_file(handle, entity, "beta.txt", cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .open_with_menu
            .is_none())?,
        "new file inherited the old submenu"
    );
    hover(
        handle,
        ("file-menu-action", FileAction::OpenWith as usize),
        cx,
    )
    .await?;
    polish::frames(handle, cx, 18).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .open_with_menu
            .is_some()
            && this.dialog.is_none())?,
        "right-click Open With did not cascade on hover: {:?}",
        inspect(handle, entity, cx, |this, _, _| (
            this.open_with_menu,
            this.dialog,
            this.selected()
                .iter()
                .map(|e| e.display_name.clone())
                .collect::<Vec<_>>(),
            this.error.clone()
        ))?
    );
    polish::capture(handle, "open-with-context", cx)?;
    let alternate = inspect(handle, entity, cx, |this, _, _| {
        this.open_with_applications
            .iter()
            .enumerate()
            .find(|(_, app)| !app.is_default)
            .map(|(index, app)| (index, app.path.clone()))
    })?
    .context("native fixture has no alternate text handler")?;
    click(handle, ("open-with-option", 3000 + alternate.0), cx)?;
    wait(handle, entity, cx, "captured alternate launch", |_| {
        workspace::testing::open_with_launches().len() == 2
    })
    .await?;
    ensure!(
        workspace::testing::open_with_launches()[1] == (vec![root.join("beta.txt")], alternate.1),
        "alternate handler reused the old file or wrong application"
    );
    let beta = aether_core::Location::Local(root.join("beta.txt"));
    wait(
        handle,
        entity,
        cx,
        "alternate application file in recents",
        |_| {
            store
                .recents()
                .is_ok_and(|items| items.first() == Some(&beta) && items.contains(&alpha))
        },
    )
    .await?;
    completed.push("right-click-cascade-opens-a-different-file-with-an-alternate-app");
    workspace::testing::stop_open_with_capture();

    store.remove_recents(std::slice::from_ref(&beta))?;
    right_click_file(handle, entity, "beta.txt", cx).await?;
    hover(
        handle,
        ("file-menu-action", FileAction::OpenWith as usize),
        cx,
    )
    .await?;
    let invalid = inspect(handle, entity, cx, |this, _, _| {
        this.open_with_applications
            .iter()
            .position(|app| app.is_default)
    })?
    .context("no default app for failure check")?;
    entity.update(cx, |this, _| {
        this.open_with_applications[invalid].path = root.join("not-installed.app");
    });
    click(handle, ("open-with-option", 3000 + invalid), cx)?;
    wait(handle, entity, cx, "failed application launch", |this| {
        this.error.is_some()
    })
    .await?;
    ensure!(
        !store.recents()?.contains(&beta)
            && std::fs::read(root.join("beta.txt"))? == b"beta fixture\n",
        "failed launch recorded or modified a file"
    );
    entity.update(cx, |this, cx| {
        this.error = None;
        cx.notify();
    });
    completed.push("failed-open-with-keeps-the-file-out-of-recents-and-preserves-its-data");

    right_click_file(handle, entity, "beta.txt", cx).await?;
    click(
        handle,
        ("file-menu-action", FileAction::OpenWith as usize),
        cx,
    )?;
    polish::frames(handle, cx, 12).await?;
    key(handle, "end", cx)?;
    key(handle, "enter", cx)?;
    wait(handle, entity, cx, "Open With management", |this| {
        this.dialog == Some(Dialog::OpenWith)
    })
    .await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.dialog_selection.len()
            == 1
            && this.dialog_selection[0].path == root.join("beta.txt"))?,
        "management snapshot refers to an old selection"
    );
    key(handle, "escape", cx)?;
    completed.push("other-app-and-default-management-remain-available-for-the-current-selection");

    right_click_file(handle, entity, "alpha.txt", cx).await?;
    key(handle, "home", cx)?;
    let menu = ElementId::from("file-actions");
    let count = handle.update(cx, |_, window, _| {
        window
            .find_all_by_role(Role::MenuItem)
            .iter()
            .filter(|item| item.path().contains(&menu))
            .count()
    })?;
    let mut paths_focused = false;
    for _ in 0..count {
        let paths = probe_bounds(handle, ("file-menu-action", FileAction::CopyPaths as usize))?;
        paths_focused = handle.update(cx, |_, window, _| {
            window.find_all_by_role(Role::MenuItem).iter().any(|item| {
                item.path().contains(&menu)
                    && item.bounds().contains(&paths.center())
                    && item.focused() == Some(true)
            })
        })?;
        if paths_focused {
            break;
        }
        key(handle, "down", cx)?;
    }
    ensure!(paths_focused, "keyboard navigation did not reach CopyPaths");
    polish::frames(handle, cx, 12).await?;
    let names = probe_bounds(handle, ("file-menu-action", FileAction::CopyNames as usize))?;
    let paths = probe_bounds(handle, ("file-menu-action", FileAction::CopyPaths as usize))?;
    ensure!(
        paths.top() > names.bottom() && paths.top() - names.bottom() < px(28.),
        "copy path is not adjacent to copy filename"
    );
    polish::capture(handle, "copy-file-path-adjacent-and-tight-menu-edge", cx)?;
    key(handle, "enter", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .native_clipboard
            .borrow()
            .read_text())??
            == Some(root.join("alpha.txt").display().to_string()),
        "copy file path did not publish the selected absolute path"
    );
    polish::frames(handle, cx, 30).await?;
    row(
        handle,
        entity,
        "beta.txt",
        Modifiers {
            platform: true,
            ..Modifiers::default()
        },
        1,
        cx,
    )?;
    let expected = inspect(handle, entity, cx, |this, _, _| {
        this.selected()
            .iter()
            .map(|entry| crate::app::location_display(&entry.key.0))
            .collect::<Vec<_>>()
            .join("\n")
    })?;
    ensure!(
        expected.lines().count() == 2,
        "multi-selection fixture was not established"
    );
    key(handle, "cmd-shift-c", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .native_clipboard
            .borrow()
            .read_text())??
            == Some(expected),
        "copy path shortcut lost multi-selection/newline semantics"
    );
    completed
        .push("copy-file-path-adjacent-menu-and-shortcut-copy-absolute-single-and-multiple-paths");

    right_click_file(handle, entity, "destination", cx).await?;
    click(
        handle,
        ("file-menu-action", FileAction::OpenWith as usize),
        cx,
    )?;
    polish::frames(handle, cx, 12).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .open_with_menu
            .is_none()
            && this.dialog.is_none()
            && !this.file_action_enabled(FileAction::OpenWith))?,
        "folders exposed the file-only application submenu"
    );
    key(handle, "escape", cx)?;
    completed.push("folders-keep-open-with-disabled");
    Ok(())
}
