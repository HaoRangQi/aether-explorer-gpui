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
pub fn cancel_window_work(cx: &mut App) {
    let windows = cx
        .try_global::<Windows>()
        .map(|w| w.0.clone())
        .unwrap_or_default();
    for (_, entity) in windows {
        let _ = entity.update(cx, |this, _| {
            for tab in &this.tabs {
                for pane in &tab.panes {
                    pane.cancel.cancel();
                    pane.watcher_cancel.cancel();
                }
            }
            this.ai_cancel.cancel();
            this.remote_cancel.cancel();
            this.deletion_cancel.cancel();
            this.preview_sizes.clear();
        });
    }
}
pub fn register_menus(cx: &mut App) {
    cx.set_menus([
        Menu::new("Aether Explorer").items([
            MenuItem::action(tr("设置"), ShowSettings),
            MenuItem::separator(),
            MenuItem::action(tr("退出"), Quit),
        ]),
        Menu::new(tr("文件")).items([
            MenuItem::action(tr("新建标签"), NewTab),
            MenuItem::action(tr("新建窗口"), NewWindow),
            MenuItem::action(tr("将标签移到新窗口"), MoveTabToNewWindow),
            MenuItem::action(tr("标签与窗口"), ShowTabWindowMenu),
            MenuItem::action(tr("打开"), OpenSelection),
            MenuItem::action(tr("重命名"), Rename),
            MenuItem::action(tr("关闭标签"), CloseTab),
            MenuItem::action(tr("重新打开关闭的标签"), ReopenClosedTab),
            MenuItem::separator(),
            MenuItem::action(tr("移到废纸篓"), TrashFiles),
        ]),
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
        Menu::new(tr("帮助")).items([
            MenuItem::action(tr("快捷键"), ShowHelp),
            MenuItem::action(tr("AI 助手"), ShowAI),
        ]),
    ]);
}
pub fn install(services: Arc<AppServices>, paths: AppPaths, cx: &mut App) {
    cx.set_global(Windows::default());
    cx.set_global(crate::state::closed_tabs::ClosedTabs::default());
    register_menus(cx);
    let guard = services.clone();
    let _ =
        aether_platform::updater::set_installation_guard(Rc::new(move || !active_tasks(&guard)));
    let status = StatusItem::new().ok();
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
                    let _ = entity.update(cx, |this, cx| {
                        if this.quit_when_idle
                            && !active_tasks(&this.services)
                            && !this.settings_saving
                        {
                            cancel_window_work(cx);
                            cx.quit();
                        }
                    });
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
pub fn register_window(handle: AnyWindowHandle, entity: &Entity<Explorer>, cx: &mut App) {
    cx.global_mut::<Windows>()
        .0
        .push((handle, entity.downgrade()));
    let weak = entity.downgrade();
    let _ = handle.update(cx, |_, window, cx| {
        window.on_window_should_close(cx, move |_, cx| {
            weak.update(cx, |this, cx| {
                if this.tabs.is_empty() {
                    return true;
                }
                if this.dialog.is_some() || this.settings_saving || active_tasks(&this.services) {
                    this.dialog = Some(Dialog::QuitConfirm);
                    cx.notify();
                    false
                } else {
                    true
                }
            })
            .unwrap_or(true)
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
