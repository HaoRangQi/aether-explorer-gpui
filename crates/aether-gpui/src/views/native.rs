use crate::{app::*, i18n::tr, services::AppServices};
use aether_core::domain::Location;
use aether_platform::{
    AppPaths,
    status_item::{StatusAction, StatusItem},
};
use gpui_kit::*;
use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
    rc::Rc,
    sync::Arc,
    time::Duration,
};

actions!(
    aether,
    [
        GoHomeDirectory,
        GoDesktop,
        GoDownloads,
        PermanentDelete,
        UnavailablePermanentDelete
    ]
);

#[cfg(test)]
mod tests;

#[derive(Default)]
pub(crate) struct Windows(
    pub Vec<(AnyWindowHandle, WeakEntity<Explorer>)>,
    pub Option<super::tabs::DragSession>,
);
impl Global for Windows {}

fn open_external_paths(
    paths: Vec<PathBuf>,
    windows: &[(AnyWindowHandle, WeakEntity<Explorer>)],
    cx: &mut App,
) {
    let mut directories = BTreeSet::new();
    for path in paths {
        let directory = if path.is_dir() {
            Some(path)
        } else {
            path.parent().map(Path::to_path_buf)
        };
        if let Some(directory) = directory {
            directories.insert(directory);
        }
        if directories.len() >= 8 {
            break;
        }
    }
    let Some((handle, entity)) = windows.last().cloned() else {
        return;
    };
    for directory in directories {
        let entity = entity.clone();
        let _ = handle.update(cx, |_, window, cx| {
            if let Some(entity) = entity.upgrade() {
                entity.update(cx, |this, cx| {
                    if this.tabs.iter().any(|tab| {
                        matches!(&tab.pane().location, Location::Local(path) if path == &directory)
                    }) {
                        return;
                    }
                    eprintln!("AETHER_FINDER_OPEN {}", directory.display());
                    window.activate_window();
                    this.new_tab(Location::Local(directory.clone()), window, cx);
                });
            }
        });
    }
}
pub fn active_tasks(services: &AppServices) -> bool {
    services
        .tasks
        .snapshot()
        .iter()
        .any(|t| !t.state.is_terminal())
}

pub(crate) fn quit_after_cleanup(cx: &mut App) {
    // 发起退出时当前窗口可能仍在更新。等它归还给 GPUI 后再逐窗清理，避免重复借用。
    cx.defer(|cx| {
        cancel_window_work(cx);
        cx.quit();
    });
}

fn cancel_window_work(cx: &mut App) {
    let windows = cx
        .try_global::<Windows>()
        .map(|w| w.0.clone())
        .unwrap_or_default();
    for (_, entity) in windows {
        let _ = entity.update(cx, |this, _| {
            for tab in &mut this.tabs {
                for pane in &mut tab.panes {
                    pane.estimates = None;
                    pane.cancel.cancel();
                    pane.watcher_cancel.cancel();
                }
            }
            this.ai_cancel.cancel();
            this.remote_draft.invalidate();
            this.deletion_cancel.cancel();
            this.preview_sizes.clear();
        });
    }
}

fn file_menu_items(permanent_delete_enabled: bool) -> Vec<MenuItem> {
    vec![
        MenuItem::action(tr("新建标签"), NewTab),
        MenuItem::action(tr("新建窗口"), NewWindow),
        MenuItem::action(tr("将标签移到新窗口"), MoveTabToNewWindow),
        MenuItem::action(tr("标签与窗口"), ShowTabWindowMenu),
        MenuItem::action(tr("打开"), OpenSelection),
        MenuItem::action(tr("重命名"), Rename),
        MenuItem::action(tr("智能操作"), ShowAI),
        MenuItem::action(tr("关闭标签"), CloseTab),
        MenuItem::action(tr("重新打开关闭的标签"), ReopenClosedTab),
        MenuItem::separator(),
        MenuItem::action(tr("移到废纸篓"), TrashFiles),
        // AppKit 会按动作可用性重新校验；关闭偏好时不提供可执行动作。
        if permanent_delete_enabled {
            MenuItem::action(tr("永久删除…"), PermanentDelete)
        } else {
            MenuItem::action(tr("永久删除…"), UnavailablePermanentDelete).disabled(true)
        },
    ]
}

#[cfg(any(target_os = "macos", test))]
fn dock_menu_items() -> Vec<MenuItem> {
    vec![
        MenuItem::action(tr("新建窗口"), NewWindow),
        MenuItem::action(tr("新建标签"), NewTab),
        MenuItem::separator(),
        MenuItem::submenu(Menu::new(tr("前往")).items([
            MenuItem::action(tr("个人目录"), GoHomeDirectory),
            MenuItem::action(tr("桌面"), GoDesktop),
            MenuItem::action(tr("下载"), GoDownloads),
            MenuItem::action(tr("快速前往"), ShowQuickJump),
        ])),
        MenuItem::separator(),
        MenuItem::action(tr("设置"), ShowSettings),
    ]
}

pub fn register_menus(permanent_delete_enabled: bool, cx: &mut App) {
    cx.set_menus([
        Menu::new("Aether Explorer").items([
            MenuItem::action(tr("设置"), ShowSettings),
            MenuItem::separator(),
            MenuItem::action(tr("退出"), Quit),
        ]),
        Menu::new(tr("文件")).items(file_menu_items(permanent_delete_enabled)),
        Menu::new(tr("编辑")).items([
            MenuItem::action(tr("复制"), CopyFiles),
            MenuItem::action(tr("剪切"), CutFiles),
            MenuItem::action(tr("粘贴到此处"), PasteFiles),
            MenuItem::action(tr("全选"), SelectAll),
            MenuItem::action(tr("取消选择"), DeselectAll),
            MenuItem::action(tr("反选"), InvertSelection),
        ]),
        Menu::new(tr("显示")).items([
            MenuItem::action(tr("列表"), ListMode),
            MenuItem::action(tr("网格"), GridMode),
            MenuItem::action(tr("分栏"), ColumnMode),
            MenuItem::action(tr("双栏"), DualMode),
            MenuItem::action(tr("刷新"), Refresh),
            MenuItem::action(tr("文件信息"), ShowInfo),
            MenuItem::action(tr("显示隐藏文件"), ToggleHidden),
        ]),
        Menu::new(tr("前往")).items([
            MenuItem::action(tr("后退"), Back),
            MenuItem::action(tr("前进"), Forward),
            MenuItem::action(tr("上级目录"), Parent),
            MenuItem::action(tr("编辑路径"), FocusPath),
        ]),
        Menu::new(tr("帮助")).items([MenuItem::action(tr("快捷键"), ShowHelp)]),
    ]);
    #[cfg(target_os = "macos")]
    cx.set_dock_menu(dock_menu_items());
}

fn menu_window(cx: &App) -> Option<(AnyWindowHandle, WeakEntity<Explorer>)> {
    let windows = cx.try_global::<Windows>()?;
    let live = cx.windows();
    let active = cx.active_window();
    let eligible = |(handle, entity): &&(AnyWindowHandle, WeakEntity<Explorer>)| {
        live.contains(handle) && entity.upgrade().is_some()
    };
    windows
        .0
        .iter()
        .filter(eligible)
        .find(|(handle, _)| Some(*handle) == active)
        .or_else(|| windows.0.iter().rev().find(eligible))
        .cloned()
}

fn register_window_menu_fallback<A: Action>(
    services: Arc<AppServices>,
    paths: AppPaths,
    create_only: bool,
    cx: &mut App,
) {
    cx.on_action(move |action: &A, cx| {
        // 窗口动作先处理；Dock 未激活窗口时才补派发，避免重复执行。
        if cx.active_window().is_some() {
            return;
        }
        let action = action.boxed_clone();
        let services = services.clone();
        let paths = paths.clone();
        // 全局冒泡仍可能借用窗口，下一轮再进入窗口更新边界。
        cx.defer(move |cx| {
            let mut target = menu_window(cx);
            if target.is_none() {
                if let Err(error) = crate::app::open_default_window(services, paths, cx) {
                    eprintln!("Aether menu could not open a window: {error}");
                    return;
                }
                cx.activate(true);
                if create_only {
                    return;
                }
                target = menu_window(cx);
            }
            if let Some((handle, _)) = target {
                let _ = handle.update(cx, |_, window, cx| {
                    window.activate_window();
                    cx.activate(true);
                    // 新窗的首帧先建立原动作树，再派发设置或快速前往。
                    window.on_next_frame(move |window, cx| window.dispatch_action(action, cx));
                });
            }
        });
    });
}

fn register_location_menu_action<A: Action>(
    services: Arc<AppServices>,
    paths: AppPaths,
    suffix: &'static str,
    cx: &mut App,
) {
    cx.on_action(move |_: &A, cx| {
        let location = Location::Local(paths.home.join(suffix));
        let services = services.clone();
        let paths = paths.clone();
        cx.defer(move |cx| {
            if let Some((handle, entity)) = menu_window(cx) {
                let _ = handle.update(cx, |_, window, cx| {
                    let _ = entity.update(cx, |this, cx| {
                        if this.dialog.is_some() {
                            return;
                        }
                        this.navigate(location, window, cx);
                        this.focus.focus(window, cx);
                        window.activate_window();
                        cx.activate(true);
                    });
                });
            } else if let Err(error) = crate::app::open_window(services, paths, location, cx) {
                eprintln!("Aether menu could not open a location: {error}");
            } else {
                cx.activate(true);
            }
        });
    });
}

fn register_menu_actions(services: Arc<AppServices>, paths: AppPaths, cx: &mut App) {
    register_window_menu_fallback::<NewWindow>(services.clone(), paths.clone(), true, cx);
    register_window_menu_fallback::<NewTab>(services.clone(), paths.clone(), true, cx);
    register_window_menu_fallback::<ShowQuickJump>(services.clone(), paths.clone(), false, cx);
    register_window_menu_fallback::<ShowSettings>(services.clone(), paths.clone(), false, cx);
    register_location_menu_action::<GoHomeDirectory>(services.clone(), paths.clone(), "", cx);
    register_location_menu_action::<GoDesktop>(services.clone(), paths.clone(), "Desktop", cx);
    register_location_menu_action::<GoDownloads>(services, paths, "Downloads", cx);
    cx.on_action(|_: &PermanentDelete, cx| {
        cx.defer(|cx| {
            if let Some((handle, entity)) = menu_window(cx) {
                let _ = handle.update(cx, |_, window, cx| {
                    let _ = entity.update(cx, |this, cx| {
                        if this.file_shortcuts_allowed(window) {
                            this.run_file_action(
                                super::file_actions::FileAction::PermanentDelete,
                                window,
                                cx,
                            );
                        }
                    });
                });
            }
        });
    });
}
pub fn install(services: Arc<AppServices>, paths: AppPaths, cx: &mut App) {
    cx.set_global(Windows::default());
    cx.set_global(crate::state::closed_tabs::ClosedTabs::default());
    register_menu_actions(services.clone(), paths.clone(), cx);
    register_menus(services.startup_settings.bool("enablePermanentDelete"), cx);
    let guard = services.clone();
    let _ =
        aether_platform::updater::set_installation_guard(Rc::new(move || !active_tasks(&guard)));
    let status = if crate::ui_test::pinned_display() {
        None
    } else {
        StatusItem::new().ok()
    };
    let inbox = std::env::var_os("AETHER_FINDER_INBOX")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/tmp/aether-finder-inbox"));
    cx.spawn(async move |cx| {
        loop {
            cx.background_executor()
                .timer(Duration::from_millis(250))
                .await;
            cx.update(|cx| {
                cx.global_mut::<Windows>()
                    .0
                    .retain(|(_, entity)| entity.upgrade().is_some());
                let _ = aether_platform::updater::poll_pending_install();
                let windows = cx.global::<Windows>().0.clone();
                if !windows.is_empty() {
                    for request in crate::finder_links::pending_requests(&inbox) {
                        match crate::finder_links::parse_request(&request) {
                            Ok(paths) => {
                                for path in &paths {
                                    eprintln!("AETHER_FINDER_REQUEST {}", path.display());
                                }
                                open_external_paths(paths, &windows, cx);
                            }
                            Err(error) => {
                                eprintln!("Aether Finder service request failed: {error}")
                            }
                        }
                    }
                }
                for (_, entity) in windows {
                    if entity
                        .update(cx, Explorer::try_finish_quit)
                        .unwrap_or(false)
                    {
                        return;
                    }
                }
                if let Some(status) = &status {
                    while let Ok(action) = status.receiver.try_recv() {
                        match action {
                            StatusAction::ShowWindow => {
                                if let Some((handle, _)) = cx.global::<Windows>().0.last().cloned()
                                {
                                    let _ = handle.update(cx, |_, window, cx| {
                                        window.activate_window();
                                        cx.activate(true);
                                    });
                                } else {
                                    let _ = crate::app::open_default_window(
                                        services.clone(),
                                        paths.clone(),
                                        cx,
                                    );
                                }
                            }
                            StatusAction::NewWindow => {
                                let _ = crate::app::open_default_window(
                                    services.clone(),
                                    paths.clone(),
                                    cx,
                                );
                            }
                            StatusAction::Refresh => cx.dispatch_action(&Refresh),
                            StatusAction::CheckUpdates => {
                                let _ = aether_platform::updater::check_for_updates();
                            }
                            StatusAction::Quit => cx.dispatch_action(&Quit),
                        }
                    }
                }
            });
        }
    })
    .detach();
}

fn window_close_allowed(
    has_tabs: bool,
    has_dialog: bool,
    settings_saving: bool,
    settings_dirty: bool,
    tasks_active: bool,
) -> bool {
    !has_tabs || !(has_dialog || settings_saving || settings_dirty || tasks_active)
}

fn can_close_window(this: &mut Explorer, cx: &mut Context<Explorer>) -> bool {
    if window_close_allowed(
        !this.tabs.is_empty(),
        this.dialog.is_some(),
        this.settings_saving,
        this.settings_dirty,
        active_tasks(&this.services),
    ) {
        true
    } else {
        this.dialog = Some(Dialog::QuitConfirm);
        cx.notify();
        false
    }
}

#[cfg(windows)]
pub(crate) fn request_close_window(
    this: &mut Explorer,
    window: &mut Window,
    cx: &mut Context<Explorer>,
) {
    if can_close_window(this, cx) {
        window.remove_window();
    }
}

pub fn register_window(handle: AnyWindowHandle, entity: &Entity<Explorer>, cx: &mut App) {
    cx.global_mut::<Windows>()
        .0
        .push((handle, entity.downgrade()));
    let weak = entity.downgrade();
    let _ = handle.update(cx, |_, window, cx| {
        window.on_window_should_close(cx, move |_, cx| {
            weak.update(cx, can_close_window).unwrap_or(true)
        })
    });
}

impl Explorer {
    pub(crate) fn native_dialog<T: 'static>(
        &self,
        selection: impl std::future::Future<Output = aether_core::Result<T>> + 'static,
        cx: &mut Context<Self>,
        done: impl FnOnce(&mut Self, aether_core::Result<T>, &mut Context<Self>) + 'static,
    ) {
        cx.spawn(async move |this, cx| {
            let result = selection.await;
            let _ = this.update(cx, |this, cx| {
                done(this, result, cx);
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn native_dialog_in<T: 'static>(
        &self,
        selection: impl std::future::Future<Output = aether_core::Result<T>> + 'static,
        window: &Window,
        cx: &mut Context<Self>,
        done: impl FnOnce(&mut Self, aether_core::Result<T>, &mut Window, &mut Context<Self>) + 'static,
    ) {
        let handle = window.window_handle();
        cx.spawn(async move |this, cx| {
            let result = selection.await;
            let _ = handle.update(cx, |_, window, cx| {
                let _ = this.update(cx, |this, cx| {
                    done(this, result, window, cx);
                    cx.notify();
                });
            });
        })
        .detach();
    }
}
