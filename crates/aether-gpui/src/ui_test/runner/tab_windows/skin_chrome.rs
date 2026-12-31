//! 同一窗口切换外部皮肤，按真实布局坐标验证拖动、控件和地址候选。
use super::*;
use gpui_kit::test::TestWindowExt as _;
use theme_menus::bounds;

async fn terminal_keys(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<()> {
    handle.update(cx, |_, window, cx| {
        entity.read(cx).focus.clone().focus(window, cx)
    })?;
    let terminal = bounds(handle, "open-terminal")?;
    let original = entity.read_with(cx, |this, _| this.settings.string("terminalApp").to_owned());
    theme_menus::right_click(handle, terminal.center(), cx).await?;
    ensure!(settings_position::present(handle, "terminal-switcher", cx)?);
    key(handle, "cmd-2", cx)?;
    key(handle, "cmd-a", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, window, cx| {
            this.tab().mode() == ViewMode::List
                && this.selected().is_empty()
                && !this.file_shortcuts_allowed(window)
                && !this.navigation_shortcuts_allowed(window, cx)
        })?,
        "terminal menu leaked a shortcut into the directory"
    );
    let initial = handle
        .update(cx, |_, window, cx| window.focused(cx))?
        .context("no terminal focus")?;
    key(handle, "right", cx)?;
    ensure!(
        !handle.update(cx, |_, window, _| initial.is_focused(window))?,
        "arrow did not move focus"
    );
    key(handle, "escape", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, window, _| {
            this.focus.is_focused(window) && this.settings.string("terminalApp") == original
        })?,
        "escape did not return to the file area without changing terminal"
    );
    theme_menus::right_click(handle, terminal.center(), cx).await?;
    key(handle, "right", cx)?;
    key(handle, "left", cx)?;
    // MaterialButton 在松键时提交，不只派发 KeyDown。
    handle.update(cx, |_, window, cx| window.press("enter", cx))?;
    polish::frames(handle, cx, 3).await?;
    ensure!(!settings_position::present(
        handle,
        "terminal-switcher",
        cx
    )?);
    ensure!(
        inspect(handle, entity, cx, |this, window, _| {
            this.focus.is_focused(window) && this.settings.string("terminalApp") == original
        })?,
        "confirming current terminal must only dismiss"
    );
    Ok(())
}

fn check_drag(
    handle: AnyWindowHandle,
    from: Point<Pixels>,
    moves: bool,
    cx: &mut AsyncApp,
) -> Result<()> {
    let before = frame(handle, cx)?;
    drag_events(handle, from, from + point(px(21.), px(56.)), true, cx)?;
    let after = frame(handle, cx)?;
    ensure!(
        if moves {
            (after.x - before.x - 21.).abs() <= 1. && (after.y - before.y - 56.).abs() <= 1.
        } else {
            after == before
        },
        "drag at {from:?}: expected move={moves}, before={before:?}, after={after:?}"
    );
    if moves {
        place(handle, before, cx)?;
    }
    Ok(())
}

pub(crate) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&'static str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let skins = PathBuf::from(std::env::var_os("AETHER_SKIN_FIXTURES").context("Missing skins")?);
    wait(handle, entity, cx, "listing", |this| {
        this.tab().pane().loading == LoadState::Ready && this.can_transfer_tabs()
    })
    .await?;
    let tab = entity.read_with(cx, |this, _| this.tab().id);
    let grip = bounds(handle, "window-drag-handle")?;
    check_drag(
        handle,
        point(grip.right() + px(3.), grip.center().y),
        true,
        cx,
    )?;
    entity.update(cx, |this, _| this.settings_saving = true);
    check_drag(handle, grip.center(), true, cx)?;
    entity.update(cx, |this, _| this.settings_saving = false);
    check_drag(
        handle,
        bounds(handle, "toggle-sidebar")?.center(),
        false,
        cx,
    )?;
    completed.push("original-title-gap-and-sidebar-control");
    let title = point(
        bounds(handle, "file-toolbar")?.left() + px(28.),
        bounds(handle, "view-switcher")?.center().y,
    );
    check_drag(handle, title, true, cx)?;
    for button in [
        "open-terminal",
        "pane-layout-trigger",
        "dual-layout",
        "directory-search",
    ] {
        check_drag(handle, bounds(handle, button)?.center(), false, cx)?;
    }
    completed.push("shared-directory-title-drag-excludes-tools");
    terminal_keys(handle, entity, cx).await?;
    completed.push("original-terminal-menu-owns-keys-and-returns-focus");
    for (skin, title) in [
        ("canvas", point(px(132.), px(30.))),
        ("arc", point(px(104.), px(35.))),
        ("finder-classic", point(px(430.), px(6.))),
    ] {
        let bytes = std::fs::read(skins.join(format!("{skin}.json")))?;
        let package = aether_core::skin_plugins::SkinPackage::parse(&bytes)?;
        entity.update(cx, |this, cx| {
            this.change_skins(
                |r| {
                    r.install(&bytes)?;
                    r.select(&package.id)
                },
                cx,
            );
        });
        settings_controls::saved(handle, entity, cx).await?;
        polish::frames(handle, cx, 6).await?;
        ensure!(entity.read_with(cx, |this, _| this.appearance.id == package.id));
        check_drag(handle, title, true, cx)?;
    }
    completed.push("canvas-heading-arc-rail-finder-title-move-window");
    for name in ["演示一", "演示二", "演示三", "演示四", "演示五", "演示六"] {
        std::fs::create_dir(root.join(name))?;
    }
    for (width, height, shot) in [(1200., 800., "wide"), (900., 600., "compact")] {
        toolbar_layout::resize_to(handle, width, height, cx).await?;
        let title = bounds(handle, "folder-title")?;
        let first = bounds(handle, "tree-NewFolder")?;
        let terminal = bounds(handle, "open-terminal")?;
        let last = bounds(handle, "tree-Refresh")?;
        let views = bounds(handle, "view-switcher")?;
        let search = bounds(handle, "directory-search")?;
        let files = bounds(handle, "tree-files")?;
        ensure!(
            title.size.width > px(0.)
                && title.right() <= first.left()
                && first.right() <= terminal.left()
                && terminal.right() <= last.left()
                && last.right() <= views.left()
                && views.right() <= search.left()
                && search.right() <= px(width)
                && [first, terminal, last, search]
                    .iter()
                    .all(|b| (b.center().y - views.center().y).abs() <= px(1.))
                && files.top() <= title.bottom() + px(1.),
            "{shot}: expected inline tools and files just below the title: {title:?} {first:?} {terminal:?} {last:?} {views:?} {search:?} {files:?}"
        );
        check_drag(handle, title.center(), true, cx)?;
        check_drag(
            handle,
            point(views.left() - px(2.), views.center().y),
            true,
            cx,
        )?;
        for target in [
            bounds(handle, "tree-Back")?,
            terminal,
            search,
            bounds(handle, "toggle-tabs")?,
            bounds(handle, ("view", 1usize))?,
            first,
            last,
        ] {
            check_drag(handle, target.center(), false, cx)?;
        }
        click(handle, ("view", 1usize), cx)?;
        ensure!(entity.read_with(cx, |this, _| this.tab().mode() == ViewMode::Grid));
        click(handle, ("view", 0usize), cx)?;
        click(handle, "tree-NewFolder", cx)?;
        ensure!(entity.read_with(cx, |this, _| this.dialog == Some(Dialog::NewFolder)));
        key(handle, "escape", cx)?;
        let generation = entity.read_with(cx, |this, _| this.tab().pane().generation);
        click(handle, "tree-Refresh", cx)?;
        wait(handle, entity, cx, "refresh", |this| {
            this.tab().pane().generation > generation
                && this.tab().pane().loading == LoadState::Ready
        })
        .await?;
        terminal_keys(handle, entity, cx).await?;
        click(handle, "toggle-tabs", cx)?;
        let after_click = entity.read_with(cx, |this, _| this.skin_ui.values["showTabs"]);
        key(handle, "shift-enter", cx)?;
        ensure!(
            entity.read_with(cx, |this, _| this.skin_ui.values["showTabs"] == after_click),
            "modified Enter must not activate a skin button"
        );
        key(handle, "space", cx)?;
        ensure!(entity.read_with(cx, |this, _| this.skin_ui.values["showTabs"] != after_click));
        polish::capture(handle, &format!("tools-{shot}"), cx)?;
        key(handle, "cmd-l", cx)?;
        text(handle, &format!("{}/演示", root.display()), cx)?;
        wait(handle, entity, cx, "six completions", |this| {
            !this.path_suggestions.loading && this.path_suggestions.rows.len() == 6
        })
        .await?;
        polish::frames(handle, cx, 3).await?;
        let bar = bounds(handle, "address-bar")?;
        let menu = bounds(handle, "path-suggestions")?;
        ensure!(
            menu.left() == bar.left()
                && menu.size.width == bar.size.width
                && menu.top() >= px(0.)
                && menu.bottom() < bar.top()
                && bounds(handle, ("path-option", 5usize))?.bottom() <= menu.bottom(),
            "bottom address {bar:?} and menu {menu:?}"
        );
        key(handle, "up", cx)?;
        ensure!(entity.read_with(cx, |this, _| this.path_suggestions.selected == Some(5)));
        polish::capture(handle, &format!("suggestions-{shot}"), cx)?;
        if width > 900. {
            key(handle, "escape", cx)?;
        } else {
            click(handle, ("path-option", 5usize), cx)?;
            wait(handle, entity, cx, "clicked suggestion", |this| {
                !this.path_editing
                    && this
                        .local_directory()
                        .is_some_and(|p| p.parent() == Some(root))
            })
            .await?;
        }
    }
    ensure!(entity.read_with(cx, |this, _| this.tabs.len() == 1 && this.tab().id == tab));
    completed.push("finder-wide-compact-tools-inputs-switcher-and-bottom-suggestions");
    completed.push("finder-disabled-and-terminal-hit-targets-and-keyboard-isolation");
    Ok(())
}
