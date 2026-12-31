use super::*;
use crate::views::file_actions::FileAction;
use gpui_kit::test::{TestQueryExt as _, TestWindowExt as _};

fn assert_blank_menu(handle: AnyWindowHandle, selected: bool, cx: &mut AsyncApp) -> Result<()> {
    handle.update(cx, |_, window, cx| -> Result<()> {
        window.render_frame(cx);
        let scope = ElementId::from("file-actions");
        let rows = window
            .find_all_by_role(Role::MenuItem)
            .into_iter()
            .filter(|row| row.path().contains(&scope))
            .collect::<Vec<_>>();
        for source in [
            "新建文件夹",
            "新建文件",
            "粘贴到此处",
            "刷新",
            "显示隐藏文件",
        ] {
            let label = crate::i18n::tr(source);
            ensure!(
                rows.iter().any(|row| row.label() == Some(label.as_str())),
                "blank menu is missing {label}; labels={:?}",
                rows.iter().map(|row| row.label()).collect::<Vec<_>>()
            );
        }
        for source in ["打开", "打开方式", "重命名", "复制", "剪切", "移动到…"] {
            let label = crate::i18n::tr(source);
            ensure!(
                !rows.iter().any(|row| row.label() == Some(label.as_str())),
                "blank menu contains file action {label}"
            );
        }
        let label = crate::i18n::tr("取消选择");
        let deselect = rows
            .iter()
            .find(|row| row.label() == Some(label.as_str()))
            .context("blank menu is missing Deselect all")?;
        ensure!(
            deselect.disabled() == (!selected).then_some(true),
            "blank menu Deselect all state does not match selection: {deselect:?}"
        );
        Ok(())
    })?
}

fn action(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    action: FileAction,
    cx: &mut AsyncApp,
) -> Result<()> {
    handle.update(cx, |_, window, cx| {
        entity.update(cx, |this, cx| this.run_file_action(action, window, cx))
    })?;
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
    for name in ["alpha.txt", "beta.txt"] {
        let id = list_columns::check_id(handle, entity, 0, Some(name), cx)?;
        click(handle, id, cx)?;
    }
    let before = inspect(handle, entity, cx, |this, _, _| {
        this.tab().pane().selection.selected.clone()
    })?;
    ensure!(before.len() == 2, "selection fixture");
    right_blank(handle, entity, cx)?;
    polish::frames(handle, cx, 12).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .tab()
            .pane()
            .selection
            .selected
            == before)?,
        "blank context click cleared the checked files"
    );
    assert_blank_menu(handle, true, cx)?;
    polish::capture(handle, "blank-menu-with-checked-files", cx)?;
    click(
        handle,
        ("file-menu-action", FileAction::DeselectAll as usize),
        cx,
    )?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.selected().is_empty())?,
        "blank menu Deselect all did not clear selection"
    );
    right_blank(handle, entity, cx)?;
    polish::frames(handle, cx, 12).await?;
    assert_blank_menu(handle, false, cx)?;
    key(handle, "escape", cx)?;
    for name in ["alpha.txt", "beta.txt"] {
        let id = list_columns::check_id(handle, entity, 0, Some(name), cx)?;
        click(handle, id, cx)?;
    }
    right_blank(handle, entity, cx)?;
    polish::frames(handle, cx, 12).await?;
    assert_blank_menu(handle, true, cx)?;
    completed.push("blank-menu-keeps-background-actions-and-working-deselect-with-checked-files");
    key(handle, "escape", cx)?;
    action(handle, entity, FileAction::AI, cx)?;
    polish::frames(handle, cx, 12).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.dialog_selection.len()
            == 2
            && this.ai_file_sources().len() == 2)?,
        "AI lost the selected files"
    );
    completed.push("blank-context-click-preserves-selection-and-ai-file-scope");
    click(handle, "organize-describe", cx)?;
    click(handle, "ai-instruction", cx)?;
    text(handle, "第一行", cx)?;
    key(handle, "enter", cx)?;
    text(handle, "第二行", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, cx| this
            .input("instruction", cx)
            == "第一行\n第二行")?,
        "AI input is not a multiline text area"
    );
    let input = theme_menus::bounds(handle, "ai-instruction")?;
    ensure!(
        input.size.height >= px(96.),
        "AI input has fewer than three visible rows: {input:?}"
    );
    polish::capture(handle, "ai-three-line-input", cx)?;
    let start = theme_menus::bounds(handle, "ai-input-resize")?.center();
    let target = start + point(px(0.), px(72.));
    resize_input(handle, start, target, cx)?;
    polish::frames(handle, cx, 12).await?;
    let expanded = theme_menus::bounds(handle, "ai-instruction")?;
    ensure!(
        expanded.size.height >= input.size.height + px(60.),
        "drag did not enlarge AI input"
    );
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .ai_settings
            .input_resize
            .is_none())?,
        "resize remained active after release"
    );
    polish::capture(handle, "ai-expanded-input", cx)?;
    let start = theme_menus::bounds(handle, "ai-input-resize")?.center();
    resize_input(handle, start, start - point(px(0.), px(72.)), cx)?;
    polish::frames(handle, cx, 12).await?;
    ensure!(
        (theme_menus::bounds(handle, "ai-instruction")?.size.height - input.size.height).abs()
            < px(2.),
        "AI input did not shrink back to three rows"
    );
    click(handle, "dialog-cancel", cx)?;
    completed.push("ai-input-starts-with-three-lines-and-enter-inserts-newline");
    completed.push("ai-input-drag-expands-shrinks-and-releases");
    action(handle, entity, FileAction::AI, cx)?;
    click(handle, "organize-describe", cx)?;
    handle.update(cx, |_, window, cx| {
        window.resize(size(px(900.), px(600.)));
        entity.update(cx, |this, cx| this.set_setting("mode", json!("dark"), cx));
    })?;
    polish::frames(handle, cx, 16).await?;
    let input = theme_menus::bounds(handle, "ai-instruction")?;
    let cancel = theme_menus::bounds(handle, "dialog-cancel")?;
    ensure!(
        input.bottom() < cancel.top() && cancel.bottom() <= px(600.),
        "narrow AI dialog obscures input or actions"
    );
    polish::capture(handle, "ai-dark-900x600", cx)?;
    click(handle, "dialog-cancel", cx)?;
    handle.update(cx, |_, window, cx| {
        window.resize(size(px(1200.), px(800.)));
        entity.update(cx, |this, cx| this.set_setting("mode", json!("light"), cx));
    })?;
    polish::frames(handle, cx, 16).await?;

    action(handle, entity, FileAction::DeselectAll, cx)?;
    inspect(handle, entity, cx, |this, _, _| {
        this.native_clipboard.borrow_mut().write_text("plain text")
    })??;
    ensure!(
        !inspect(handle, entity, cx, |this, _, _| this
            .file_action_enabled(FileAction::Paste))?,
        "plain text enabled file paste"
    );
    right_blank(handle, entity, cx)?;
    polish::frames(handle, cx, 12).await?;
    polish::capture(handle, "paste-disabled", cx)?;
    click(handle, ("file-menu-action", FileAction::Paste as usize), cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.dialog.is_none())?,
        "disabled paste opened an operation"
    );
    key(handle, "escape", cx)?;
    inspect(handle, entity, cx, |this, _, _| {
        this.native_clipboard.borrow_mut().write_files(
            &[root.join("alpha.txt")],
            aether_core::platform::TransferIntent::Copy,
        )
    })??;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .file_action_enabled(FileAction::Paste))?,
        "file copy did not enable paste"
    );
    right_blank(handle, entity, cx)?;
    polish::frames(handle, cx, 12).await?;
    polish::capture(handle, "paste-enabled", cx)?;
    key(handle, "escape", cx)?;
    inspect(handle, entity, cx, |this, _, _| {
        this.native_clipboard
            .borrow_mut()
            .write_text("plain text again")
    })??;
    ensure!(
        !inspect(handle, entity, cx, |this, _, _| this
            .file_action_enabled(FileAction::Paste))?,
        "paste stayed enabled after clipboard replacement"
    );
    completed.push("file-paste-enabled-state-follows-real-clipboard-content");

    // 新测试配置没有默认 ZIP 提供方；通过真实审阅选择官方插件。
    click(handle, "settings", cx)?;
    click(handle, ("settings-section", 8usize), cx)?;
    for action in [
        "code-install:example.zip-archive",
        "code-zip:example.zip-archive:zip",
    ] {
        plugin_archive::review(handle, entity, action, cx).await?;
        plugin_archive::confirm_review(handle, entity, cx).await?;
        click(handle, "dismiss-notice", cx)?;
    }
    click(handle, "settings-back-to-files", cx)?;
    row(handle, entity, "alpha.txt", Modifiers::default(), 1, cx)?;
    action(handle, entity, FileAction::Compress, cx)?;
    polish::frames(handle, cx, 12).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, cx| this.input("name", cx)
            == "alpha.txt.zip")?,
        "archive dialog has no source-based default name"
    );
    polish::capture(handle, "archive-default-name", cx)?;
    click(handle, "dialog-confirm", cx)?;
    let output = root.join("alpha.txt.zip");
    let task = plugin_archive::file_task(handle, entity, &output, cx).await?;
    ensure!(task.state == aether_core::TaskState::Succeeded && output.is_file());
    ensure!(entity.read_with(cx, |this, _| this.dialog.is_none()));
    ensure!(root.join("alpha.txt").is_file(), "archive removed source");
    completed.push("archive-default-name-submits-directly-without-second-confirmation");
    row(handle, entity, "alpha.txt", Modifiers::default(), 1, cx)?;
    action(handle, entity, FileAction::Compress, cx)?;
    polish::frames(handle, cx, 12).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, cx| this.input("name", cx)
            == "alpha.txt 2.zip")?,
        "default archive name did not avoid existing output"
    );
    let original = std::fs::read(root.join("alpha.txt.zip"))?;
    for invalid in ["", "../escaped", "alpha.txt.zip"] {
        key(handle, "cmd-a", cx)?;
        key(handle, "backspace", cx)?;
        if !invalid.is_empty() {
            text(handle, invalid, cx)?;
        }
        key(handle, "enter", cx)?;
        wait(handle, entity, cx, "archive name validation", |this| {
            !this.dialog_busy && this.dialog_error.is_some()
        })
        .await?;
        ensure!(
            inspect(handle, entity, cx, |this, _, _| this.dialog
                == Some(Dialog::Compress))?,
            "archive validation left name dialog"
        );
        ensure!(
            std::fs::read(root.join("alpha.txt.zip"))? == original
                && !root.join(".zip").exists()
                && !root.parent().unwrap().join("escaped.zip").exists(),
            "invalid archive name modified files"
        );
    }
    key(handle, "cmd-a", cx)?;
    text(handle, "我的压缩包", cx)?;
    key(handle, "enter", cx)?;
    let output = root.join("我的压缩包.zip");
    let task = plugin_archive::file_task(handle, entity, &output, cx).await?;
    ensure!(task.state == aether_core::TaskState::Succeeded && output.is_file());
    ensure!(entity.read_with(cx, |this, _| this.dialog.is_none()));
    completed.push("archive-custom-name-validation-and-conflict-preserve-existing-output");
    row(handle, entity, "alpha.txt.zip", Modifiers::default(), 1, cx)?;
    action(handle, entity, FileAction::Trash, cx)?;
    wait(handle, entity, cx, "trash executes directly", |this| {
        this.dialog.is_none() && !root.join("alpha.txt.zip").exists()
    })
    .await?;
    ensure!(
        root.join("alpha.txt").is_file(),
        "trash touched an unselected file"
    );
    completed.push("trash-runs-directly-and-keeps-unselected-files");
    click(handle, "history", cx)?;
    wait(handle, entity, cx, "trash history", |this| {
        !this.history_loading
            && this
                .history_records
                .first()
                .is_some_and(|record| record.category == "trash" && record.status == "success")
            && this
                .services
                .tasks
                .snapshot()
                .iter()
                .all(|task| task.state.is_terminal())
    })
    .await?;
    polish::capture(handle, "direct-trash-recorded", cx)?;
    let can_undo = entity.read_with(cx, |this, _| this.history_records[0].can_undo);
    if cfg!(target_os = "macos") {
        ensure!(can_undo, "local macOS trash receipt missing");
    }
    if can_undo {
        click(handle, ("undo", 0usize), cx)?;
        wait(
            handle,
            entity,
            cx,
            "restore archived fixture from trash",
            |this| {
                root.join("alpha.txt.zip").is_file()
                    && this
                        .services
                        .tasks
                        .snapshot()
                        .iter()
                        .all(|task| task.state.is_terminal())
            },
        )
        .await?;
        ensure!(std::fs::read(root.join("alpha.txt.zip"))? == original);
    }
    completed.push("direct-trash-records-success-and-honors-platform-restoration-capability");
    go(handle, entity, root, cx).await?;
    use crate::state::list_columns::Column;
    for column in Column::ALL {
        entity.update(cx, |this, cx| {
            this.set_setting(
                "listColumns",
                if column == Column::Name {
                    json!(["name"])
                } else {
                    json!(["name", column.id()])
                },
                cx,
            );
            this.tab_mut().browser_mut().sort = crate::state::projection::Sort::Unsorted;
            this.tab_mut().browser_mut().descending = false;
            cx.notify();
        });
        polish::frames(handle, cx, 12).await?;
        click(handle, format!("list-heading-0-{}", column.id()), cx)?;
        if column == Column::Ordinal {
            polish::frames(handle, cx, 2).await?;
            ensure!(entity.read_with(cx, |this, _| this.tab().browser().sort
                == crate::state::projection::Sort::Unsorted));
            continue;
        }
        wait(handle, entity, cx, "optional column ascending", |this| {
            Some(this.tab().browser().sort) == column.sort()
                && !this.tab().browser().descending
                && this.tab().pane().loading == LoadState::Ready
        })
        .await?;
        click(handle, format!("list-heading-0-{}", column.id()), cx)?;
        wait(handle, entity, cx, "optional column descending", |this| {
            Some(this.tab().browser().sort) == column.sort()
                && this.tab().browser().descending
                && this.tab().pane().loading == LoadState::Ready
        })
        .await?;
    }
    entity.update(cx, |this, cx| {
        this.set_setting(
            "listColumns",
            json!(["name", "modified", "size", "kind"]),
            cx,
        )
    });
    polish::frames(handle, cx, 12).await?;
    polish::capture(handle, "sortable-column-headings", cx)?;
    completed.push("all-eight-visible-and-optional-column-headers-sort-in-both-directions");
    toolbar_toggle_states(handle, entity, root, cx).await?;
    completed.push("toolbar-preview-and-hidden-toggles-show-active-state-and-follow-panel-close");
    context_targets(handle, entity, root, completed, cx).await?;
    Ok(())
}

pub(super) async fn context_targets(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let directory = root.join("context-targets");
    std::fs::create_dir_all(directory.join("selected-directory"))?;
    std::fs::write(directory.join("item.txt"), b"context target fixture")?;
    handle.update(cx, |_, window, _| window.resize(size(px(1200.), px(800.))))?;
    for mode in ["cmd-1", "cmd-2", "cmd-3"] {
        go(handle, entity, &directory, cx).await?;
        key(handle, mode, cx)?;
        polish::frames(handle, cx, 16).await?;
        action(handle, entity, FileAction::DeselectAll, cx)?;
        polish::frames(handle, cx, 3).await?;
        let id = list_columns::check_id(handle, entity, 0, Some("selected-directory"), cx)?;
        click(handle, id, cx)?;
        let selected = inspect(handle, entity, cx, |this, _, _| {
            this.tab().pane().selection.selected.clone()
        })?;
        ensure!(
            selected.len() == 1,
            "{mode}: directory checkbox fixture: {selected:?}"
        );
        let position = inspect(handle, entity, cx, |this, _, _| {
            this.pointer
                .rows
                .borrow()
                .get(&(
                    this.tab().pane().id,
                    selected.iter().next().unwrap().clone(),
                ))
                .map(Bounds::center)
        })?
        .context("selected directory has no bounds")?;
        theme_menus::right_click(handle, position, cx).await?;
        ensure!(
            handle.update(cx, |_, window, _| window
                .find_all_by_label(&crate::i18n::tr("复制"))
                .iter()
                .any(
                    |row| row.role() == Some(Role::MenuItem) && row.disabled().is_none()
                ))?,
            "{mode}: file right-click lost Copy"
        );
        key(handle, "escape", cx)?;
        polish::frames(handle, cx, 30).await?;
        right_blank(handle, entity, cx)?;
        polish::frames(handle, cx, 16).await?;
        polish::capture(
            handle,
            &format!("blank-menu-checked-{}", mode.replace('-', "")),
            cx,
        )?;
        assert_blank_menu(handle, true, cx)
            .with_context(|| format!("{mode}: blank menu after file-menu dismissal"))?;
        ensure!(
            inspect(handle, entity, cx, |this, _, _| this
                .tab()
                .pane()
                .selection
                .selected
                == selected)?,
            "{mode}: blank menu changed checkbox selection"
        );
        let old_tab = inspect(handle, entity, cx, |this, _, _| this.tab().id)?;
        let count = inspect(handle, entity, cx, |this, _, _| this.tabs.len())?;
        click(
            handle,
            ("file-menu-action", FileAction::OpenInTab as usize),
            cx,
        )?;
        wait(
            handle,
            entity,
            cx,
            "background new tab uses current directory",
            |this| {
                this.tabs.len() == count + 1
                    && this.local_directory().as_deref() == Some(directory.as_path())
                    && this.tab().pane().loading == LoadState::Ready
            },
        )
        .await?;
        ensure!(
            inspect(handle, entity, cx, |this, _, _| this
                .tabs
                .iter()
                .find(|tab| tab.id == old_tab)
                .is_some_and(|tab| tab.pane().selection.selected == selected))?,
            "{mode}: background navigation lost the source selection"
        );
        key(handle, "cmd-w", cx)?;
        polish::frames(handle, cx, 12).await?;
    }
    completed.push(
        "list-grid-and-miller-use-hit-target-for-menu-and-current-directory-for-background-open",
    );
    entity.update(cx, |this, cx| {
        this.set_setting("useSystemContextMenu", json!(true), cx)
    });
    settings_controls::saved(handle, entity, cx).await?;
    polish::frames(handle, cx, 12).await?;
    let entries =
        native_menus::interact(handle, None, cx, |cx| right_blank(handle, entity, cx)).await?;
    for expected in [
        FileAction::NewFolder,
        FileAction::NewFile,
        FileAction::DeselectAll,
    ] {
        ensure!(
            entries.contains(&(expected as i64, true)),
            "native blank menu lost {expected:?}: {entries:?}"
        );
    }
    ensure!(
        !entries
            .iter()
            .any(|(id, _)| *id == FileAction::Copy as i64 || *id == FileAction::OpenWith as i64),
        "native blank menu contains file actions"
    );
    native_menus::interact(handle, Some(FileAction::DeselectAll as i64), cx, |cx| {
        right_blank(handle, entity, cx)
    })
    .await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.selected().is_empty())?,
        "native blank Deselect all did not run"
    );
    entity.update(cx, |this, cx| {
        this.set_setting("useSystemContextMenu", json!(false), cx)
    });
    settings_controls::saved(handle, entity, cx).await?;
    completed
        .push("native-blank-menu-keeps-directory-actions-and-executes-deselect-with-selection");
    Ok(())
}

async fn toolbar_toggle_states(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    cx: &mut AsyncApp,
) -> Result<()> {
    toolbar_layout::show_all(handle, entity, cx).await?;
    std::fs::write(root.join(".toolbar-hidden"), "hidden fixture\n")?;
    for (mode, width, height) in [("light", 1200., 800.), ("dark", 900., 600.)] {
        entity.update(cx, |this, cx| this.set_setting("mode", json!(mode), cx));
        settings_controls::saved(handle, entity, cx).await?;
        handle.update(cx, |_, window, _| {
            window.resize(size(px(width), px(height)))
        })?;
        row(handle, entity, "alpha.txt", Modifiers::default(), 1, cx)?;
        ensure!(
            inspect(handle, entity, cx, |this, _, _| !this.show_preview
                && !this.settings.bool("showHiddenFiles"))?,
            "toolbar toggles must begin inactive"
        );
        polish::frames(handle, cx, 12).await?;
        polish::capture(handle, &format!("toolbar-toggles-off-{mode}"), cx)?;
        click(handle, "preview-toggle", cx)?;
        click(handle, "hidden-toggle", cx)?;
        wait(
            handle,
            entity,
            cx,
            "preview and hidden files enabled",
            |this| {
                this.show_preview
                    && this.settings.bool("showHiddenFiles")
                    && this
                        .tab()
                        .pane()
                        .entries
                        .iter()
                        .any(|entry| entry.display_name == ".toolbar-hidden")
            },
        )
        .await?;
        settings_controls::saved(handle, entity, cx).await?;
        polish::frames(handle, cx, 12).await?;
        polish::capture(handle, &format!("toolbar-toggles-on-{mode}"), cx)?;
        click(handle, "close-preview", cx)?;
        ensure!(
            inspect(handle, entity, cx, |this, _, _| !this.show_preview
                && this.settings.bool("showHiddenFiles"))?,
            "closing the panel must clear only the preview toggle"
        );
        click(handle, "hidden-toggle", cx)?;
        wait(handle, entity, cx, "hidden files disabled", |this| {
            !this.settings.bool("showHiddenFiles")
                && !this
                    .tab()
                    .pane()
                    .entries
                    .iter()
                    .any(|entry| entry.display_name == ".toolbar-hidden")
        })
        .await?;
        settings_controls::saved(handle, entity, cx).await?;
        polish::frames(handle, cx, 12).await?;
        polish::capture(handle, &format!("toolbar-toggles-restored-{mode}"), cx)?;
    }
    Ok(())
}

fn right_blank(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let viewport = inspect(handle, entity, cx, |this, _, _| {
        *this.pointer.viewport.borrow()
    })?;
    let position = point(viewport.left() + px(120.), viewport.bottom() - px(30.));
    ensure!(
        inspect(handle, entity, cx, |this, _, _| !this
            .pointer
            .rows
            .borrow()
            .values()
            .any(|bounds| bounds.contains(&position)))?,
        "blank right-click fixture hit a file"
    );
    handle.update(cx, |_, window, cx| {
        window.dispatch_event(
            PlatformInput::MouseMove(MouseMoveEvent {
                position,
                modifiers: Modifiers::default(),
                pressed_button: None,
            }),
            cx,
        );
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
    Ok(())
}

fn resize_input(
    handle: AnyWindowHandle,
    start: Point<Pixels>,
    target: Point<Pixels>,
    cx: &mut AsyncApp,
) -> Result<()> {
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
    handle.update(cx, |_, window, cx| {
        window.dispatch_event(
            PlatformInput::MouseMove(MouseMoveEvent {
                position: target,
                modifiers: Modifiers::default(),
                pressed_button: Some(MouseButton::Left),
            }),
            cx,
        );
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
