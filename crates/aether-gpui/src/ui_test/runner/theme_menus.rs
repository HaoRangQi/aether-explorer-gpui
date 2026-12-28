use super::*;
use crate::{theme, views::file_actions::FileAction};
use gpui_kit::test::{ElementSnapshot, TestQueryExt as _, TestWindowExt as _};
use gpui_kit_material::{color::ColorRole, theme::color, tokens::state};

pub(super) fn package() -> aether_core::theme_plugins::ThemePackage {
    aether_core::theme_plugins::ThemePackage::parse(include_bytes!(
        "../../../../../plugins/themes/chinese-elegance-v2.json"
    ))
    .expect("valid official theme fixture")
}

pub(super) fn palette_id(index: usize) -> String {
    let package = package();
    format!(
        "theme-palette:{}:{}",
        package.id, package.contributes.palettes[index].id
    )
}

pub(super) async fn install_fixture(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<()> {
    entity.update(cx, |this, cx| {
        this.change_theme_plugins(
            |registry| {
                let package = package();
                let id = package.id.clone();
                registry.install(package, true)?;
                registry.set_enabled(&id, true)
            },
            cx,
        );
    });
    saved(handle, entity, cx).await
}

pub(super) fn bounds(handle: AnyWindowHandle, id: impl Into<ElementId>) -> Result<Bounds<Pixels>> {
    let id = id.into();
    super::super::BOUNDS
        .with(|all| all.borrow().get(&(handle.window_id(), id.clone())).copied())
        .with_context(|| format!("{id} has no rendered bounds"))
}

pub(super) fn menu_rows(
    handle: AnyWindowHandle,
    menu: &'static str,
    cx: &mut AsyncApp,
) -> Result<Vec<ElementSnapshot>> {
    handle.update(cx, |_, window, cx| {
        window.render_frame(cx);
        let scope = ElementId::from(menu);
        window
            .find_all_by_role(Role::MenuItem)
            .into_iter()
            .filter(|row| row.path().contains(&scope))
            .collect()
    })
}

fn action_row(
    handle: AnyWindowHandle,
    action: FileAction,
    cx: &mut AsyncApp,
) -> Result<ElementSnapshot> {
    let rows = menu_rows(handle, "file-actions", cx)?;
    let mark = bounds(handle, ("file-menu-action", action as usize))?;
    rows.into_iter()
        .find(|row| row.bounds().contains(&mark.center()))
        .with_context(|| format!("{action:?} has no rendered menu row"))
}

pub(super) fn paint_matches(
    handle: AnyWindowHandle,
    position: Point<Pixels>,
    expected: Rgba,
    label: &str,
    cx: &mut AsyncApp,
) -> Result<()> {
    handle.update(cx, |_, window, cx| -> Result<()> {
        window.render_frame(cx);
        let image = window.render_to_image()?;
        let viewport = window.viewport_size();
        ensure!(
            position.x >= px(0.)
                && position.y >= px(0.)
                && position.x < viewport.width
                && position.y < viewport.height,
            "{label} sample lies outside the viewport: {position:?}"
        );
        let x = (f32::from(position.x) * image.width() as f32 / f32::from(viewport.width)) as u32;
        let y = (f32::from(position.y) * image.height() as f32 / f32::from(viewport.height)) as u32;
        let actual = image.get_pixel(x, y).0;
        let expected =
            [expected.r, expected.g, expected.b].map(|channel| (channel * 255.).round() as u8);
        ensure!(
            actual[..3]
                .iter()
                .zip(expected)
                .all(|(actual, expected)| actual.abs_diff(expected) <= 3),
            "{label} painted {:?}, expected {expected:?} at {position:?}",
            &actual[..3]
        );
        Ok(())
    })?
}

fn row_paint(
    handle: AnyWindowHandle,
    row: &ElementSnapshot,
    expected: Rgba,
    label: &str,
    cx: &mut AsyncApp,
) -> Result<()> {
    let bounds = row.bounds();
    // 行首内边距没有文字或图标，避开圆角后直接采样实际像素。
    paint_matches(
        handle,
        point(bounds.left() + px(5.), bounds.center().y),
        expected,
        label,
        cx,
    )
}

fn disabled_trash_ink(handle: AnyWindowHandle, cx: &mut AsyncApp) -> Result<()> {
    let mark = bounds(handle, ("file-menu-action", FileAction::Trash as usize))?;
    let expected = state::layer(
        theme::menu_colors().surface,
        color(ColorRole::ERROR),
        state::DISABLED_CONTENT,
    );
    handle.update(cx, |_, window, cx| -> Result<()> {
        window.render_frame(cx);
        let image = window.render_to_image()?;
        let scale = window.scale_factor();
        let expected =
            [expected.r, expected.g, expected.b].map(|channel| (channel * 255.).round() as u8);
        let mut matching = 0;
        for y in (f32::from(mark.top()) * scale) as u32..(f32::from(mark.bottom()) * scale) as u32 {
            for x in
                (f32::from(mark.left()) * scale) as u32..(f32::from(mark.right()) * scale) as u32
            {
                if x < image.width()
                    && y < image.height()
                    && image.get_pixel(x, y).0[..3]
                        .iter()
                        .zip(expected)
                        .all(|(actual, expected)| actual.abs_diff(expected) <= 4)
                {
                    matching += 1;
                }
            }
        }
        ensure!(
            matching >= 3,
            "disabled Trash icon bypassed the 38% destructive emphasis"
        );
        Ok(())
    })?
}

pub(super) async fn move_pointer(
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
    polish::frames(handle, cx, 20).await
}

pub(super) async fn right_click(
    handle: AnyWindowHandle,
    position: Point<Pixels>,
    cx: &mut AsyncApp,
) -> Result<()> {
    move_pointer(handle, position, cx).await?;
    handle.update(cx, |_, window, cx| {
        window.dispatch_event(
            PlatformInput::MouseDown(MouseDownEvent {
                position,
                button: MouseButton::Right,
                modifiers: Modifiers::default(),
                click_count: 1,
                first_mouse: false,
            }),
            cx,
        );
        window.dispatch_event(
            PlatformInput::MouseUp(MouseUpEvent {
                position,
                button: MouseButton::Right,
                modifiers: Modifiers::default(),
                click_count: 1,
            }),
            cx,
        );
    })?;
    polish::frames(handle, cx, 30).await
}

async fn selected_menu(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<()> {
    row(handle, entity, "alpha.txt", Modifiers::default(), 1, cx)?;
    let position = inspect(handle, entity, cx, |this, _, _| {
        let entry = this
            .selected()
            .pop()
            .context("fixture file was not selected")?;
        this.pointer
            .rows
            .borrow()
            .get(&(this.tab().pane().id, entry.key))
            .map(Bounds::center)
            .context("selected fixture has no row bounds")
    })??;
    right_click(handle, position, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            let selected = this.selected();
            selected.len() == 1 && selected[0].display_name == "alpha.txt" && !selected[0].is_dir
        })?,
        "the selected-file context menu lost its single local file"
    );
    Ok(())
}

async fn close_menu(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    context: bool,
    cx: &mut AsyncApp,
) -> Result<()> {
    key(handle, "escape", cx)?;
    polish::frames(handle, cx, 35).await?;
    ensure!(
        menu_rows(handle, "file-actions", cx)?.is_empty(),
        "Escape left the menu mounted"
    );
    ensure!(
        inspect(handle, entity, cx, |this, window, _| {
            this.open_with_menu.is_none()
                && !this.more_menu
                && (!context || this.focus.is_focused(window))
        })?,
        "Escape did not restore the menu owner and file focus"
    );
    Ok(())
}

pub(super) async fn saved(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "theme settings saved", |this| {
        !this.settings_dirty && !this.settings_saving
    })
    .await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.error.is_none())?,
        "saving the selected theme left an application error"
    );
    polish::frames(handle, cx, 50).await
}

pub(super) async fn activate_action(
    handle: AnyWindowHandle,
    action: FileAction,
    cx: &mut AsyncApp,
) -> Result<()> {
    let target = action_row(handle, action, cx)?;
    let steps = menu_rows(handle, "file-actions", cx)?
        .into_iter()
        // AccessKit 的 disabled 是单向标志：启用时观察值为 None。
        .filter(|row| row.disabled().is_none())
        .position(|row| row.path() == target.path())
        .with_context(|| format!("{action:?} is not in the enabled keyboard sequence"))?;
    key(handle, "home", cx)?;
    for _ in 0..steps {
        key(handle, "down", cx)?;
    }
    polish::frames(handle, cx, 10).await?;
    ensure!(
        action_row(handle, action, cx)?.focused() == Some(true),
        "keyboard navigation did not reach {action:?}"
    );
    key(handle, "enter", cx)
}

async fn action_dialogs(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    for (action, dialog) in [
        (FileAction::Tag, Dialog::Tag),
        (FileAction::AddToTray, Dialog::FileTrays),
    ] {
        selected_menu(handle, entity, cx).await?;
        activate_action(handle, action, cx).await?;
        wait(handle, entity, cx, "menu action dialog", |this| {
            this.dialog == Some(dialog) && !this.dialog_busy && !this.file_trays.loading
        })
        .await?;
        key(handle, "escape", cx)?;
        polish::frames(handle, cx, 35).await?;
    }
    selected_menu(handle, entity, cx).await?;
    let owner = action_row(handle, FileAction::OpenWith, cx)?;
    move_pointer(handle, owner.bounds().center(), cx).await?;
    key(handle, "end", cx)?;
    key(handle, "enter", cx)?;
    wait(handle, entity, cx, "Open With management", |this| {
        this.dialog == Some(Dialog::OpenWith)
    })
    .await?;
    key(handle, "escape", cx)?;
    polish::frames(handle, cx, 35).await?;
    completed.push("themed-menus-still-open-tags-file-trays-and-open-with-management");
    Ok(())
}

pub(super) async fn enable_palette_library(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<()> {
    if !inspect(handle, entity, cx, |this, _, _| {
        this.settings.bool("showMorePalettes")
    })? {
        click(handle, ("settings-section", 8usize), cx)?;
        category_settings::reveal_setting(handle, 8, "showMorePalettes", cx)?;
        click(handle, "showMorePalettes", cx)?;
        settings_controls::saved(handle, entity, cx).await?;
        click(handle, ("settings-section", 0usize), cx)?;
        polish::frames(handle, cx, 8).await?;
    }
    Ok(())
}

pub(super) async fn reveal_palette(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    index: usize,
    cx: &mut AsyncApp,
) -> Result<()> {
    enable_palette_library(handle, entity, cx).await?;
    // 重新发布当前树的 bounds，避免拿已卸载的色板卡片判断展开状态。
    let card = ElementId::from(palette_id(index));
    super::super::BOUNDS.with(|all| {
        all.borrow_mut().remove(&(handle.window_id(), card.clone()));
    });
    entity.update(cx, |_, cx| cx.notify());
    draw(handle, cx)?;
    if bounds(handle, card.clone()).is_err() {
        category_settings::reveal_setting(handle, 0, "settings-palette-library-toggle", cx)?;
        click(handle, "settings-palette-library-toggle", cx)?;
        polish::frames(handle, cx, 35).await?;
    }
    category_settings::reveal_setting(handle, 0, card, cx)
}

async fn choose_palette(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    index: usize,
    dark: bool,
    cx: &mut AsyncApp,
) -> Result<()> {
    click(handle, "settings", cx)?;
    click(handle, ("settings-section", 0usize), cx)?;
    category_settings::reveal_setting(handle, 0, ("appearance-mode", 1 + usize::from(dark)), cx)?;
    click(handle, ("appearance-mode", 1 + usize::from(dark)), cx)?;
    saved(handle, entity, cx).await?;
    reveal_palette(handle, entity, index, cx).await?;
    let package = package();
    let palette = &package.contributes.palettes[index];
    let expected = inspect(handle, entity, cx, |this, _, _| {
        theme::preview_theme_tokens(palette, dark, &this.settings)
    })?;
    for (part, expected, offset) in [
        ("app", expected.app, (4., 20.)),
        ("panel", expected.panel, (2., 24.)),
        ("selected", expected.selected_bg, (4., 14.)),
        ("accent", expected.icon, (5., 5.)),
    ] {
        let area = bounds(
            handle,
            format!("theme-preview-{part}:{}:{}", package.id, palette.id),
        )?;
        paint_matches(
            handle,
            area.origin + point(px(offset.0), px(offset.1)),
            expected,
            part,
            cx,
        )?;
    }
    click(handle, palette_id(index), cx)?;
    saved(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            this.seed == theme::parse_hex(&palette.seed).unwrap()
                && this.dark == dark
                && theme::tokens() == expected
        })?,
        "the real palette click diverged from its candidate preview"
    );
    let name = format!("{}-{}", palette.id, if dark { "dark" } else { "light" });
    polish::capture(handle, &format!("theme-{name}-palette"), cx)?;
    category_settings::reveal_setting(handle, 0, "settings-theme-preview", cx)?;
    let preview = bounds(handle, ("settings-preview-file", 0usize))?;
    paint_matches(
        handle,
        point(preview.right() - px(4.), preview.center().y),
        expected.selected_bg,
        "actual selected file preview",
        cx,
    )?;
    polish::capture(handle, &format!("theme-{name}-preview"), cx)?;
    click(handle, "settings-back-to-files", cx)?;
    Ok(())
}

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    install_fixture(handle, entity, cx).await?;
    let directory = root.join("theme-colors");
    std::fs::create_dir_all(&directory)?;
    for name in ["alpha.txt", "beta.txt"] {
        std::fs::write(directory.join(name), "Theme menu fixture\n")?;
    }
    go(handle, entity, &directory, cx).await?;
    key(handle, "cmd-1", cx)?;
    handle.update(cx, |_, window, _| window.resize(size(px(1200.), px(800.))))?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| !this
            .settings
            .bool("useSystemContextMenu"))?,
        "a fresh profile must default to the themed Material menu"
    );
    for (dark, index) in [(false, 0usize), (false, 12), (true, 0), (true, 12)] {
        row(handle, entity, "alpha.txt", Modifiers::default(), 1, cx)?;
        choose_palette(handle, entity, index, dark, cx).await?;
        let name = format!(
            "{}-{}",
            package().contributes.palettes[index].id,
            if dark { "dark" } else { "light" }
        );
        selected_menu(handle, entity, cx).await?;
        move_pointer(handle, point(px(20.), px(20.)), cx).await?;
        let copy = action_row(handle, FileAction::Copy, cx)?.bounds();
        let tray = action_row(handle, FileAction::AddToTray, cx)?.bounds();
        let selection = action_row(handle, FileAction::SelectAll, cx)?.bounds();
        ensure!(
            copy.top() < tray.top() && tray.bottom() <= selection.top(),
            "{name}: selection displaced the copy/transfer actions"
        );
        for action in [
            FileAction::OpenWith,
            FileAction::AddToTray,
            FileAction::Tag,
            FileAction::Share,
            FileAction::Trash,
        ] {
            let rendered = action_row(handle, action, cx)?;
            let enabled = inspect(handle, entity, cx, |this, _, _| {
                this.file_action_enabled(action)
            })?;
            ensure!(
                enabled && rendered.disabled().is_none(),
                "{name}: {action:?} lost its enabled menu entry; enabled={enabled}, rendered={rendered:?}"
            );
        }
        let normal = action_row(handle, FileAction::Open, cx)?;
        row_paint(
            handle,
            &normal,
            theme::menu_colors().surface,
            "context menu surface",
            cx,
        )?;
        let hovered = action_row(handle, FileAction::Rename, cx)?;
        move_pointer(handle, hovered.bounds().center(), cx).await?;
        row_paint(
            handle,
            &hovered,
            state::hovered(theme::menu_colors().surface, color(ColorRole::ON_SURFACE)),
            "context menu hover",
            cx,
        )?;
        polish::capture(handle, &format!("theme-{name}-context"), cx)?;
        let open_with = action_row(handle, FileAction::OpenWith, cx)?;
        move_pointer(handle, open_with.bounds().center(), cx).await?;
        ensure!(
            inspect(handle, entity, cx, |this, _, _| this
                .open_with_menu
                .is_some())?,
            "{name}: Open With did not cascade"
        );
        let submenu = menu_rows(handle, "open-with-menu", cx)?;
        ensure!(!submenu.is_empty(), "{name}: the cascade has no rows");
        row_paint(
            handle,
            &submenu[0],
            theme::menu_colors().surface,
            "Open With surface",
            cx,
        )?;
        polish::capture(handle, &format!("theme-{name}-cascade"), cx)?;
        key(handle, "escape", cx)?;
        polish::frames(handle, cx, 25).await?;
        close_menu(handle, entity, true, cx).await?;
        let blank = inspect(handle, entity, cx, |this, window, _| -> Result<_> {
            let viewport = window.viewport_size();
            let position = point(viewport.width - px(120.), viewport.height - px(100.));
            ensure!(
                !this
                    .pointer
                    .rows
                    .borrow()
                    .values()
                    .any(|row| row.contains(&position)),
                "blank menu fixture hit a file row"
            );
            Ok(position)
        })??;
        right_click(handle, blank, cx).await?;
        ensure!(
            inspect(handle, entity, cx, |this, _, _| {
                let selected = this.selected();
                selected.len() == 1 && selected[0].display_name == "alpha.txt"
            })?,
            "blank menu cleared the file selection"
        );
        let hidden = action_row(handle, FileAction::Hidden, cx)?;
        pointer(
            handle,
            hidden.bounds().center(),
            Modifiers::default(),
            1,
            cx,
        )?;
        saved(handle, entity, cx).await?;
        // 每次从菜单切换一次，随后验证选中状态使用柔和的主题状态层。
        if !inspect(handle, entity, cx, |this, _, _| {
            this.settings.bool("showHiddenFiles")
        })? {
            right_click(handle, blank, cx).await?;
            let hidden = action_row(handle, FileAction::Hidden, cx)?;
            pointer(
                handle,
                hidden.bounds().center(),
                Modifiers::default(),
                1,
                cx,
            )?;
            saved(handle, entity, cx).await?;
        }
        right_click(handle, blank, cx).await?;
        move_pointer(handle, point(px(20.), px(20.)), cx).await?;
        row_paint(
            handle,
            &action_row(handle, FileAction::Hidden, cx)?,
            theme::menu_colors().selected,
            "selected menu item",
            cx,
        )?;
        polish::capture(handle, &format!("theme-{name}-blank"), cx)?;
        close_menu(handle, entity, true, cx).await?;
        handle.update(cx, |_, window, cx| {
            entity.update(cx, |this, cx| {
                this.run_file_action(FileAction::DeselectAll, window, cx)
            });
        })?;
        click(handle, "more-actions", cx)?;
        polish::frames(handle, cx, 30).await?;
        for action in [
            FileAction::Open,
            FileAction::OpenWith,
            FileAction::AddToTray,
            FileAction::Tag,
            FileAction::Share,
            FileAction::Trash,
        ] {
            ensure!(
                action_row(handle, action, cx)?.disabled() == Some(true),
                "{name}: {action:?} is enabled without a selection"
            );
        }
        // 已选的 Hidden 会使长菜单居中滚动，附近的 Trash 仍在可视区。
        let disabled = action_row(handle, FileAction::Trash, cx)?;
        pointer(
            handle,
            disabled.bounds().center(),
            Modifiers::default(),
            1,
            cx,
        )?;
        ensure!(
            inspect(handle, entity, cx, |this, _, _| this.more_menu
                && this.dialog.is_none())?,
            "disabled Trash dismissed or activated the menu"
        );
        row_paint(
            handle,
            &disabled,
            theme::menu_colors().surface,
            "disabled menu item",
            cx,
        )?;
        disabled_trash_ink(handle, cx)?;
        polish::capture(handle, &format!("theme-{name}-disabled"), cx)?;
        close_menu(handle, entity, false, cx).await?;
        completed.push(match (dark, index) {
            (false, 4) => "forest-light-card-preview-and-menus-match",
            (false, _) => "ocean-light-card-preview-and-menus-match",
            (true, 4) => "forest-dark-card-preview-and-menus-match",
            (true, _) => "ocean-dark-card-preview-and-menus-match",
        });
    }
    completed
        .push("forest-and-ocean-cards-paint-the-real-light-and-dark-theme-before-and-after-click");
    completed.push(
        "context-cascade-hover-selected-and-disabled-menu-pixels-use-the-current-semantic-roles",
    );
    completed.push(
        "right-click-selection-blank-area-escape-focus-and-enabled-action-contracts-remain-intact",
    );
    action_dialogs(handle, entity, completed, cx).await?;
    Ok(())
}
