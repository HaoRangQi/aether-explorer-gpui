use super::*;
use aether_platform::{
    menu::testing as native_menu,
    permissions::{self, DirectoryAccessStatus, PrivacySettingsTarget},
};
use gpui_kit::test::{TestQueryExt as _, TestWindowExt as _};
use std::{cell::RefCell, os::unix::fs::PermissionsExt, rc::Rc};

async fn frames(handle: AnyWindowHandle, cx: &mut AsyncApp) -> Result<()> {
    polish::frames(handle, cx, 32).await
}

fn activation_snapshot(cx: &mut AsyncApp) -> serde_json::Value {
    // 只作诊断，在 window update 外同时读取 GPUI 缓存与 AppKit 实际状态。
    let state = cx.update(|cx| cx.debug_state());
    let windows = state["windows"].as_array().map(|windows| {
        windows
            .iter()
            .map(|window| {
                let native = &window["platform"];
                json!({
                    "id": window["id"],
                    "updating": window["updating"],
                    "active": window["active"],
                    "visibility": window["visibility"],
                    "frame": window["frame"],
                    "native": {
                        "window_number": native["window_number"],
                        "is_visible": native["is_visible"],
                        "is_key_window": native["is_key_window"],
                        "is_main_window": native["is_main_window"],
                        "is_miniaturized": native["is_miniaturized"],
                        "is_on_active_space": native["is_on_active_space"],
                        "activated_at_least_once": native["activated_at_least_once"],
                        "request_frame_callback_installed": native["request_frame_callback_installed"],
                    },
                })
            })
            .collect::<Vec<_>>()
    });
    json!({
        "smoke_mode": crate::ui_test::is_running_smoke(),
        "active_window_id": state["active_window_id"],
        "window_stack": state["window_stack"],
        "platform": state["platform"],
        "windows": windows,
    })
}

pub(super) async fn window_activation(
    handle: AnyWindowHandle,
    expected: bool,
    phase: &str,
    cx: &mut AsyncApp,
) -> Result<()> {
    let before_request = activation_snapshot(cx);
    if expected {
        // 显式请求真实应用与窗口激活，不能依赖新窗口创建时的初始焦点。
        handle.update(cx, |_, window, cx| {
            cx.activate(true);
            window.activate_window();
        })?;
    }
    let deadline = Instant::now() + Duration::from_secs(2);
    let mut after_first_frame = None;
    loop {
        let active = handle.update(cx, |_, window, _| window.is_window_active())?;
        if active == expected {
            return Ok(());
        }
        if Instant::now() >= deadline {
            let diagnostics = json!({
                "before_request": before_request,
                "after_first_frame": after_first_frame,
                "timeout": activation_snapshot(cx),
            });
            anyhow::bail!(
                "native window activation did not change: phase={phase}, window={:?}, expected={expected}, actual={active}, diagnostics={diagnostics}",
                handle.window_id()
            );
        }
        polish::frames(handle, cx, 1).await?;
        if after_first_frame.is_none() {
            after_first_frame = Some(activation_snapshot(cx));
        }
    }
}

struct RestrictedDirectory {
    path: std::path::PathBuf,
    original: std::fs::Permissions,
}

impl Drop for RestrictedDirectory {
    fn drop(&mut self) {
        // 断言失败时也恢复测试目录，避免给后续清理留下不可读路径。
        let _ = std::fs::set_permissions(&self.path, self.original.clone());
    }
}

async fn navigate_after_access_recovery(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    cx: &mut AsyncApp,
) -> Result<()> {
    // 权限帮助消失后等待真实帧完成焦点树更新，再验证键盘入口及输入值。
    frames(handle, cx).await?;
    key(handle, "cmd-l", cx)?;
    polish::frames(handle, cx, 2).await?;
    let state = inspect(handle, entity, cx, |this, window, cx| {
        (
            this.path_editing,
            this.path_input.focus_handle(cx).is_focused(window),
            this.path_input.read(cx).value().to_string(),
            this.local_directory(),
            this.focus.is_focused(window),
            this.workspace_focus.is_focused(window),
        )
    })?;
    ensure!(
        state.0 && state.1,
        "path shortcut lost focus after permission recovery; (editing,input-focused,value,location,files-focused,workspace-focused)={state:?}"
    );
    key(handle, "cmd-a", cx)?;
    text(handle, &root.to_string_lossy(), cx)?;
    let typed = inspect(handle, entity, cx, |this, _, cx| {
        this.path_input.read(cx).value().to_string()
    })?;
    ensure!(
        typed == root.to_string_lossy(),
        "path field did not accept the return path after permission recovery: expected={root:?}, actual={typed:?}"
    );
    key(handle, "enter", cx)?;
    wait(
        handle,
        entity,
        cx,
        "return from permission fixture",
        |this| {
            this.local_directory().as_deref() == Some(root)
                && this.tab().pane().loading == LoadState::Ready
                && !this.tab().pane().projected.indices.is_empty()
        },
    )
    .await
}

fn access_actions_fit(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    index: usize,
    cx: &AsyncApp,
) -> Result<()> {
    let pane = entity.read_with(cx, |this, _| this.pointer.panes.borrow()[&index]);
    for id in [
        "access-choose-directory",
        "access-retry",
        "access-more-help",
    ] {
        let action = settings_controls::bounds(handle, (id, index))?;
        ensure!(
            action.size.width >= px(24.)
                && action.size.height >= px(24.)
                && pane.contains(&action.origin)
                && action.bottom() <= pane.bottom()
                && action.right() <= pane.right(),
            "{id} outside pane {index}: {action:?} vs {pane:?}"
        );
    }
    Ok(())
}

pub(super) async fn permission_panes(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "files", |this| {
        this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    permissions::testing::start_capture();
    entity.update(cx, |this, cx| this.set_setting("mode", "dark".into(), cx));
    let dir = root.with_extension("access");
    std::fs::create_dir(&dir)?;
    let mut restricted = Vec::new();
    click(handle, "pane-layout-trigger", cx)?;
    click(handle, ("pane-layout", 3usize), cx)?;
    wait(handle, entity, cx, "four folders", |this| {
        this.tab().panes.len() == 4
            && this
                .tab()
                .panes
                .iter()
                .all(|pane| pane.loading == LoadState::Ready)
    })
    .await?;
    check_files(handle, entity, &["alpha.txt"], cx)?;
    let preserved = entity.read_with(cx, |this, _| this.tab().panes[0].selection.selected.clone());
    ensure!(preserved.len() == 1);
    for index in [1usize, 2] {
        let path = dir.join(format!("Folder-{index}"));
        std::fs::create_dir(&path)?;
        std::fs::write(path.join(format!("visible-{index}.txt")), "after retry")?;
        restricted.push(RestrictedDirectory {
            original: std::fs::metadata(&path)?.permissions(),
            path: path.clone(),
        });
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o000))?;
        ensure!(permissions::directory_access(&path).status == DirectoryAccessStatus::Denied);
        click(handle, ("dual-pane-header", index), cx)?;
        handle.update(cx, |_, window, cx| {
            entity.update(cx, |this, cx| {
                this.navigate(aether_core::Location::Local(path), window, cx)
            });
        })?;
        wait(handle, entity, cx, "denied folder", |this| {
            this.tab().panes[index].access_denied
        })
        .await?;
    }
    toolbar_layout::resize_to(handle, 900., 600., cx).await?;
    polish::frames(handle, cx, 8).await?;
    polish::capture(handle, "permissions-four", cx)?;
    for index in [1usize, 2] {
        access_actions_fit(handle, entity, index, cx)?;
    }
    completed.push("two-permission-failures-keep-picker-and-retry-visible-in-four-panes");
    entity.update(cx, |this, cx| this.set_setting("mode", "light".into(), cx));
    settings_controls::saved(handle, entity, cx).await?;
    for (layout, shot) in [(11usize, "permissions-rows"), (10, "permissions-columns")] {
        click(handle, "pane-layout-trigger", cx)?;
        click(handle, ("pane-layout", layout), cx)?;
        polish::frames(handle, cx, 10).await?;
        polish::capture(handle, shot, cx)?;
        ensure!(entity.read_with(cx, |this, _| this.tab().layout.current()
            == crate::state::pane_layout::PaneLayout::ALL[layout]));
        for index in [1usize, 2] {
            access_actions_fit(handle, entity, index, cx)?;
        }
    }
    completed.push("permission-actions-also-fit-short-rows-and-narrow-columns");
    // 只模拟系统对话框的返回值，目录权限由真实文件系统决定。
    aether_platform::dialogs::testing::choose_directory_on_next_open(None);
    click(handle, ("access-choose-directory", 1usize), cx)?;
    polish::frames(handle, cx, 6).await?;
    ensure!(entity.read_with(cx, |this, _| this.tab().active_pane() == 1
        && this.local_directory().as_ref() == Some(&restricted[0].path)
        && this.tab().pane().access_denied));
    click(handle, ("access-retry", 2usize), cx)?;
    wait(handle, entity, cx, "still denied", |this| {
        this.tab().active_pane() == 2
            && this.tab().pane().access_denied
            && !this.file_access.checking
    })
    .await?;
    ensure!(entity.read_with(cx, |this, _| this.error.is_none()
        && this.tab().panes[1].access_denied));
    completed.push("cancelled-picker-and-failed-retry-stay-in-the-intended-pane");
    click(handle, "pane-layout-trigger", cx)?;
    click(handle, ("pane-layout", 3usize), cx)?;
    polish::frames(handle, cx, 8).await?;
    let folder = &restricted[0];
    std::fs::set_permissions(&folder.path, folder.original.clone())?;
    click(handle, ("access-retry", 1usize), cx)?;
    wait(handle, entity, cx, "restored first folder", |this| {
        let pane = this.tab().pane();
        this.tab().active_pane() == 1
            && pane.loading == LoadState::Ready
            && !pane.access_denied
            && pane
                .entries
                .iter()
                .any(|entry| entry.display_name == "visible-1.txt")
    })
    .await?;
    ensure!(inspect(handle, entity, cx, |this, window, _| this
        .focus
        .is_focused(window)
        && this.tab().panes[2].access_denied)?);
    let target = root.join("destination");
    aether_platform::dialogs::testing::choose_directory_on_next_open(Some(target.clone()));
    click(handle, ("access-choose-directory", 2usize), cx)?;
    wait(handle, entity, cx, "second pane folder chosen", |this| {
        this.tab().active_pane() == 2
            && this.local_directory().as_ref() == Some(&target)
            && this.tab().pane().loading == LoadState::Ready
            && !this.file_access.checking
    })
    .await?;
    ensure!(entity.read_with(cx, |this, _| {
        this.tab().panes[0].selection.selected == preserved
            && this.tab().panes[1]
                .entries
                .iter()
                .any(|entry| entry.display_name == "visible-1.txt")
            && this
                .tab()
                .pane()
                .entries
                .iter()
                .any(|entry| entry.display_name == "child.txt")
    }));
    ensure!(entity.read_with(cx, |this, _| this.file_access.last_check.is_none()));
    polish::frames(handle, cx, 6).await?;
    polish::capture(handle, "permissions-restored", cx)?;
    key(handle, "cmd-l", cx)?;
    ensure!(inspect(handle, entity, cx, |this, window, cx| this
        .path_editing
        && this.path_input.focus_handle(cx).is_focused(window))?);
    completed
        .push("retry-and-folder-choice-recover-independently-with-selection-and-keyboard-focus");
    key(handle, "escape", cx)?;
    toolbar_layout::resize_to(handle, 1280., 800., cx).await?;
    // B 与 C 再次打开同一受限目录。在 B 发起复查，切到 C 后仅恢复 B。
    let path = &restricted[1].path;
    for index in [2usize, 1] {
        click(handle, ("dual-pane-header", index), cx)?;
        handle.update(cx, |_, window, cx| {
            entity.update(cx, |this, cx| {
                this.navigate(aether_core::Location::Local(path.clone()), window, cx)
            });
        })?;
        wait(handle, entity, cx, "same denied path", |this| {
            this.tab().panes[index].access_denied
        })
        .await?;
    }
    key(handle, "cmd-4", cx)?;
    polish::frames(handle, cx, 8).await?;
    polish::capture(handle, "permissions-full", cx)?;
    access_actions_fit(handle, entity, 1, cx)?;
    click(handle, ("access-files-settings", 1usize), cx)?;
    key(handle, "cmd-4", cx)?;
    polish::frames(handle, cx, 8).await?;
    click(handle, ("dual-pane-header", 2usize), cx)?;
    std::fs::set_permissions(path, restricted[1].original.clone())?;
    entity.update(cx, |this, cx| this.resume_file_access_check(cx));
    wait(handle, entity, cx, "restore initiating pane only", |this| {
        this.tab().panes[1].loading == LoadState::Ready && !this.file_access.checking
    })
    .await?;
    ensure!(entity.read_with(cx, |this, _| this.tab().active_pane() == 2
        && this.tab().panes[2].access_denied
        && !this.tab().panes[1].access_denied
        && this.tab().panes[0].selection.selected == preserved));
    ensure!(permissions::testing::finish_capture() == [PrivacySettingsTarget::FilesAndFolders]);
    completed.push("return-from-settings-restores-only-the-origin-pane-even-on-identical-paths");
    Ok(())
}

async fn permission_denied_recovery(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let path = root.join("permission-denied-fixture");
    std::fs::create_dir(&path)?;
    std::fs::write(
        path.join("accessible-after-retry.txt"),
        b"permission fixture",
    )?;
    let restricted = RestrictedDirectory {
        original: std::fs::metadata(&path)?.permissions(),
        path: path.clone(),
    };
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o000))?;
    ensure!(
        permissions::directory_access(&path).status == DirectoryAccessStatus::Denied,
        "permission fixture did not deny access"
    );
    handle.update(cx, |_, window, cx| {
        entity.update(cx, |this, cx| {
            this.navigate(aether_core::Location::Local(path.clone()), window, cx)
        });
    })?;
    wait(handle, entity, cx, "typed permission failure", |this| {
        this.tab().pane().access_denied && matches!(this.tab().pane().loading, LoadState::Failed(_))
    })
    .await?;
    frames(handle, cx).await?;
    theme_menus::bounds(handle, ("file-access-help", 0usize))?;
    polish::capture(handle, "file-access-denied-help", cx)?;
    click(handle, ("access-choose-directory", 0usize), cx)?;
    frames(handle, cx).await?;
    ensure!(
        aether_platform::dialogs::testing::is_open(),
        "denied-folder picker did not open"
    );
    aether_platform::dialogs::testing::cancel();
    frames(handle, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .local_directory()
            .as_ref()
            == Some(&path))?,
        "cancelled denied-folder picker changed location"
    );
    std::fs::set_permissions(&path, restricted.original.clone())?;
    click(handle, ("access-retry", 0usize), cx)?;
    wait(handle, entity, cx, "permission recovery reload", |this| {
        !this.file_access.checking
            && !this.tab().pane().access_denied
            && this.tab().pane().loading == LoadState::Ready
            && this
                .tab()
                .pane()
                .entries
                .iter()
                .any(|entry| entry.display_name == "accessible-after-retry.txt")
    })
    .await?;
    frames(handle, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, window, _| this
            .focus
            .is_focused(window))?,
        "permission help was removed without returning focus to the file pane"
    );
    completed
        .push("typed-permission-denial-shows-local-help-cancel-preserves-path-and-retry-reloads");
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o000))?;
    entity.update(cx, |this, cx| {
        this.load_pane_contents(this.tab().active_pane(), true, cx)
    });
    wait(
        handle,
        entity,
        cx,
        "preserved refresh permission failure",
        |this| {
            this.tab().pane().access_denied
                && matches!(this.tab().pane().loading, LoadState::Partial(_))
        },
    )
    .await?;
    frames(handle, cx).await?;
    theme_menus::bounds(handle, ("file-access-help", 0usize))?;
    std::fs::set_permissions(&path, restricted.original.clone())?;
    click(handle, ("access-retry", 0usize), cx)?;
    wait(
        handle,
        entity,
        cx,
        "preserved refresh permission recovery",
        |this| {
            !this.file_access.checking
                && !this.tab().pane().access_denied
                && this.tab().pane().loading == LoadState::Ready
                && this
                    .tab()
                    .pane()
                    .entries
                    .iter()
                    .any(|entry| entry.display_name == "accessible-after-retry.txt")
        },
    )
    .await?;
    completed.push("preserved-directory-refresh-retains-typed-permission-help-and-recovers");
    navigate_after_access_recovery(handle, entity, root, cx).await?;
    completed.push("permission-recovery-keeps-path-shortcut-input-focus-and-enter-navigation");
    Ok(())
}

fn icon_color(
    handle: AnyWindowHandle,
    path: &Path,
    expected: u32,
    cx: &mut AsyncApp,
) -> Result<()> {
    let id = format!(
        "file-icon-{}",
        aether_core::Location::Local(path.to_owned()).stable_key()
    );
    let bounds = theme_menus::bounds(handle, id)?;
    handle.update(cx, |_, window, cx| -> Result<()> {
        window.render_frame(cx);
        let image = window.render_to_image()?;
        let scale = window.scale_factor();
        let expected = [
            (expected >> 16) as u8,
            (expected >> 8) as u8,
            expected as u8,
        ];
        let mut matches = 0;
        for y in
            (f32::from(bounds.top()) * scale) as u32..(f32::from(bounds.bottom()) * scale) as u32
        {
            for x in (f32::from(bounds.left()) * scale) as u32
                ..(f32::from(bounds.right()) * scale) as u32
            {
                if x < image.width()
                    && y < image.height()
                    && image.get_pixel(x, y).0[..3]
                        .iter()
                        .zip(expected)
                        .all(|(actual, expected)| actual.abs_diff(expected) <= 5)
                {
                    matches += 1;
                }
            }
        }
        ensure!(
            matches >= 2,
            "folder {path:?} did not paint {expected:?}, bounds={bounds:?}"
        );
        Ok(())
    })?
}

async fn menu_toggle_tag(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    action: i64,
    expected: Option<u32>,
    cx: &mut AsyncApp,
) -> Result<()> {
    row(handle, entity, "destination", Modifiers::default(), 1, cx)?;
    native_menus::interact(handle, Some(action), cx, |cx| {
        handle.update(cx, |_, window, cx| {
            entity.update(cx, |this, cx| {
                // 直接调用原生入口时补齐文件右键处理器负责设置的目标。
                this.pointer.context_target =
                    crate::views::file_actions::FileActionTarget::Selection;
                this.native_context_menu(window, cx)
            })
        })?;
        Ok(())
    })
    .await?;
    wait(handle, entity, cx, "tag write and folder image", |this| {
        !this.tags_updating()
            && this.tab().pane().loading == LoadState::Ready
            && this
                .tab()
                .pane()
                .entries
                .iter()
                .find(|entry| entry.path == root.join("destination"))
                .is_some_and(|entry| this.folder_tag_color(entry) == expected)
    })
    .await?;
    frames(handle, cx).await
}

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "native experience fixture", |this| {
        this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    handle.update(cx, |_, window, cx| {
        window.resize(size(px(1200.), px(800.)));
        cx.activate(true);
        window.activate_window();
    })?;
    entity.update(cx, |this, cx| {
        this.show_preview = false;
        this.set_view(ViewMode::List, cx);
    });
    frames(handle, cx).await?;
    row(handle, entity, "alpha.txt", Modifiers::default(), 1, cx)?;
    click(handle, "more-actions", cx)?;
    frames(handle, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.more_menu)?,
        "operation menu did not open"
    );
    let first = handle
        .update(cx, |_, window, _| {
            window
                .find_all_by_role(Role::MenuItem)
                .into_iter()
                .find(|item| item.path().contains(&ElementId::from("file-actions")))
                .map(|item| item.bounds())
        })?
        .context("operation menu has no rows")?;
    let viewport = handle.update(cx, |_, window, _| window.viewport_size())?;
    let outside = if first.right() + px(40.) < viewport.width {
        point(first.right() + px(28.), first.top() + px(12.))
    } else {
        point(first.left() - px(28.), first.top() + px(12.))
    };
    pointer(handle, outside, Modifiers::default(), 1, cx)?;
    frames(handle, cx).await?;
    ensure!(
        !inspect(handle, entity, cx, |this, _, _| this.more_menu
            || this.open_with_menu.is_some())?,
        "hidden cascade still swallowed an outside click"
    );
    completed.push("operation-menu-click-beside-visible-surface-closes-hidden-cascade-bounds");
    click(handle, "more-actions", cx)?;
    frames(handle, cx).await?;
    key(handle, "escape", cx)?;
    frames(handle, cx).await?;
    ensure!(
        !inspect(handle, entity, cx, |this, _, _| this.more_menu)?,
        "Escape left operation menu open"
    );
    // 外部点击会按文件区行为清空选择，动作验收前重新选中真实文件。
    row(handle, entity, "alpha.txt", Modifiers::default(), 1, cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.file_action_enabled(
            crate::views::file_actions::FileAction::Copy
        ))?,
        "Copy requires a selected file before activation"
    );
    click(handle, "more-actions", cx)?;
    frames(handle, cx).await?;
    let copy = theme_menus::bounds(
        handle,
        (
            "file-menu-action",
            crate::views::file_actions::FileAction::Copy as usize,
        ),
    )?;
    pointer(handle, copy.center(), Modifiers::default(), 1, cx)?;
    frames(handle, cx).await?;
    ensure!(
        !inspect(handle, entity, cx, |this, _, _| this.more_menu)?,
        "action left operation menu open"
    );
    completed.push("operation-menu-Escape-and-file-action-close");

    let activation_events = Rc::new(RefCell::new(Vec::new()));
    let observed_events = activation_events.clone();
    let _activation = handle.update(cx, |_, window, cx| {
        entity.update(cx, |_, cx| {
            cx.observe_window_activation(window, move |this, window, _| {
                observed_events.borrow_mut().push((
                    window.is_window_active(),
                    this.more_menu,
                    this.open_with_menu.is_some(),
                ));
            })
        })
    })?;
    let (services, paths) = inspect(handle, entity, cx, |this, _, _| {
        (this.services.clone(), this.paths.clone())
    })?;
    let (other, _) = cx.update(|cx| {
        crate::app::create_window(
            services,
            paths,
            aether_core::Location::Local(root.to_owned()),
            None,
            true,
            cx,
        )
    })?;
    window_activation(other, true, "new-secondary-window", cx).await?;
    frames(other, cx).await?;
    window_activation(handle, true, "primary-before-opening-menu", cx).await?;
    frames(handle, cx).await?;
    click(handle, "more-actions", cx)?;
    frames(handle, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, window, _| window
            .is_window_active()
            && this.more_menu)?,
        "deactivation scenario did not start with an active window and open menu"
    );
    window_activation(other, true, "secondary-while-primary-menu-open", cx).await?;
    window_activation(handle, false, "primary-deactivated-with-menu", cx).await?;
    frames(other, cx).await?;
    ensure!(
        !inspect(handle, entity, cx, |this, _, _| this.more_menu
            || this.open_with_menu.is_some())?,
        "window deactivation left menu open; activation_events(active,menu,submenu)={:?}, current={:?}",
        activation_events.borrow(),
        inspect(handle, entity, cx, |this, window, _| (
            window.is_window_active(),
            this.more_menu,
            this.open_with_menu.is_some()
        ))?
    );
    other.update(cx, |_, window, _| window.remove_window())?;
    window_activation(handle, true, "primary-after-secondary-closed", cx).await?;
    frames(handle, cx).await?;
    completed.push("operation-menu-native-window-deactivation-closes");

    row(handle, entity, "destination", Modifiers::default(), 1, cx)?;
    let images = Rc::new(RefCell::new(Vec::new()));
    let snapshot = images.clone();
    native_menus::interact(handle, None, cx, |cx| {
        cx.spawn(async move |cx| {
            cx.background_executor()
                .timer(Duration::from_millis(350))
                .await;
            *snapshot.borrow_mut() = native_menu::images();
        })
        .detach();
        handle.update(cx, |_, window, cx| {
            entity.update(cx, |this, cx| {
                this.pointer.context_target =
                    crate::views::file_actions::FileActionTarget::Selection;
                this.native_context_menu(window, cx)
            })
        })?;
        Ok(())
    })
    .await?;
    for id in 2000..2007 {
        ensure!(
            images.borrow().contains(&(id, true, false)),
            "native tag {id} has no colored non-template NSImage"
        );
    }
    completed.push("AppKit-seven-color-tags-have-real-nontemplate-images");
    icon_color(handle, &root.join("destination"), 0x5c90ff, cx)?;
    menu_toggle_tag(handle, entity, root, 2000, Some(0xff5f56), cx).await?;
    icon_color(handle, &root.join("destination"), 0xff5f56, cx)?;
    for (mode, name) in [
        (ViewMode::List, "tagged-folder-list"),
        (ViewMode::Grid, "tagged-folder-grid"),
        (ViewMode::Columns, "tagged-folder-miller"),
    ] {
        entity.update(cx, |this, cx| this.set_view(mode, cx));
        frames(handle, cx).await?;
        icon_color(handle, &root.join("destination"), 0xff5f56, cx)?;
        polish::capture(handle, name, cx)?;
    }
    entity.update(cx, |this, cx| this.set_view(ViewMode::List, cx));
    frames(handle, cx).await?;
    menu_toggle_tag(handle, entity, root, 2004, Some(0xff5f56), cx).await?;
    menu_toggle_tag(handle, entity, root, 2000, Some(0x007aff), cx).await?;
    icon_color(handle, &root.join("destination"), 0x007aff, cx)?;
    menu_toggle_tag(handle, entity, root, 2004, None, cx).await?;
    icon_color(handle, &root.join("destination"), 0x5c90ff, cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .services
            .store
            .tags_for(&aether_core::Location::Local(root.join("destination")))
            .is_ok_and(|tags| tags.is_empty()))?,
        "cleared tags persisted incorrectly"
    );
    completed.push("real-tag-add-multicolor-remove-clear-updates-list-grid-Miller-icons-and-cache");
    permission_denied_recovery(handle, entity, root, completed, cx).await?;

    click(handle, "settings", cx)?;
    click(handle, ("settings-section", 5usize), cx)?;
    frames(handle, cx).await?;
    category_settings::reveal_setting(handle, 5, "permission-choose-folder", cx)?;
    let before = inspect(handle, entity, cx, |this, _, _| {
        this.tab().pane().location.clone()
    })?;
    click(handle, "permission-choose-folder", cx)?;
    frames(handle, cx).await?;
    ensure!(
        aether_platform::dialogs::testing::is_open(),
        "file access picker did not open"
    );
    aether_platform::dialogs::testing::cancel();
    frames(handle, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.tab().pane().location
            == before)?,
        "cancelled permission picker changed location"
    );
    category_settings::reveal_setting(handle, 5, "check-permission", cx)?;
    click(handle, "check-permission", cx)?;
    wait(handle, entity, cx, "permission check", |this| {
        !this.file_access.checking && this.file_access.last_check.is_some()
    })
    .await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .file_access
            .last_check
            .as_ref()
            .and_then(|check| check.directory.as_ref())
            .is_some_and(|directory| directory.path == root
                && directory.status == DirectoryAccessStatus::Readable))?,
        "folder check did not show effective current directory access"
    );
    permissions::testing::start_capture();
    category_settings::reveal_setting(handle, 5, "permission-files-settings", cx)?;
    click(handle, "permission-files-settings", cx)?;
    frames(handle, cx).await?;
    entity.update(cx, |this, cx| this.resume_file_access_check(cx));
    wait(handle, entity, cx, "returned folder check", |this| {
        !this.file_access.checking
    })
    .await?;
    category_settings::reveal_setting(handle, 5, "open-privacy", cx)?;
    click(handle, "open-privacy", cx)?;
    frames(handle, cx).await?;
    entity.update(cx, |this, cx| this.resume_file_access_check(cx));
    wait(handle, entity, cx, "returned FDA check", |this| {
        !this.file_access.checking
    })
    .await?;
    ensure!(
        permissions::testing::finish_capture()
            == [
                PrivacySettingsTarget::FilesAndFolders,
                PrivacySettingsTarget::FullDiskAccess
            ],
        "privacy actions did not target their own settings pages"
    );
    category_settings::reveal_setting(handle, 5, "permission-directory-status", cx)?;
    polish::capture(handle, "file-access-settings", cx)?;
    completed.push(
        "permission-picker-cancels-folder-access-distinct-from-FDA-settings-and-return-recheck",
    );
    Ok(())
}
