use super::*;
use aether_core::{CancelToken, OperationResult, Progress, TaskState};
use aether_platform::updater::{self, testing::Relaunch};

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "file list ready", |this| {
        this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    handle.update(cx, |_, window, cx| {
        window.resize(size(px(1200.), px(800.)));
        entity.update(cx, |this, cx| {
            this.set_setting("mode", json!("light"), cx);
            this.page = Page::Files;
            cx.notify();
        });
    })?;
    polish::frames(handle, cx, 20).await?;
    click(handle, "transfer-manager", cx)?;
    polish::frames(handle, cx, 8).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.task_panel_open
            && this.page == Page::Files)?,
        "task button still navigates away from files"
    );
    settings_controls::bounds(handle, "tasks-empty")?;
    polish::capture(handle, "tasks-empty", cx)?;
    key(handle, "escape", cx)?;
    polish::frames(handle, cx, 8).await?;
    ensure!(
        !inspect(handle, entity, cx, |this, _, _| this.task_panel_open)?,
        "Escape did not close tasks"
    );
    completed.push("tasks-popup-empty-escape-preserves-file-page");

    let services = inspect(handle, entity, cx, |this, _, _| this.services.clone())?;
    let (release, blocked) = std::sync::mpsc::channel();
    services.submit_task_with_paths(
        "disk-copy".into(),
        "复制大型项目到归档磁盘 · 2026 年度客户交付清单与设计素材（最终版，包含修订记录和可编辑文件）.zip",
        vec!["/Volumes/Aether-task-fixture/Archive".into()],
        move |context| {
            context.report(Progress {
                bytes_completed: 512,
                bytes_total: Some(1024),
                items_completed: 3,
                items_total: Some(10),
                phase: "Copying".into(),
            });
            let _ = blocked.recv_timeout(Duration::from_secs(60));
            Ok(OperationResult {
                operation_id: "disk-copy".into(),
                state: if context.cancel.is_cancelled() {
                    TaskState::Cancelled
                } else {
                    TaskState::Succeeded
                },
                effects: vec![],
                warnings: vec![],
            })
        },
    )?;
    services
        .tasks
        .register("queue-copy", "等待复制另一个文件夹", CancelToken::new());
    wait(handle, entity, cx, "running task", |this| {
        this.services
            .tasks
            .task("disk-copy")
            .is_some_and(|task| task.state == TaskState::Running)
    })
    .await?;
    let cancelled = Relaunch::request()?;
    ensure!(cancelled.postponed && updater::installation_pending());
    let blocked_task = services.submit_task("update-write".into(), "write", |_| {
        Err(aether_core::AppError::internal("unexpected file job"))
    });
    ensure!(blocked_task.is_err_and(|error| error.kind == aether_core::AppErrorKind::Busy));
    ensure!(services.tasks.task("update-write").is_none());
    ensure!(!updater::poll_pending_install()? && cancelled.calls() == 0);
    drop(cancelled);
    ensure!(!updater::installation_pending());
    completed.push("sparkle-postpones-for-active-writes-blocks-new-tasks-and-handles-abort");
    click(handle, "transfer-manager", cx)?;
    polish::frames(handle, cx, 12).await?;
    let panel = settings_controls::bounds(handle, "active-tasks-panel")?;
    ensure!(panel.size.width == px(504.), "task panel width: {panel:?}");
    let grip = settings_controls::bounds(handle, "tasks-resize")?.center();
    tab_windows::drag_events(handle, grip, grip + point(px(-64.), px(-48.)), true, cx)?;
    polish::frames(handle, cx, 5).await?;
    let resized = settings_controls::bounds(handle, "active-tasks-panel")?;
    ensure!(
        resized.size.width > panel.size.width && resized.size.height < panel.size.height,
        "drag did not resize tasks: {panel:?} -> {resized:?}"
    );
    completed.push("tasks-bottom-left-grip-resizes-both-axes");
    polish::capture(handle, "tasks-running", cx)?;
    click(handle, "stop-task:queue-copy", cx)?;
    polish::frames(handle, cx, 6).await?;
    ensure!(
        services.tasks.task("queue-copy").unwrap().state == TaskState::Cancelled,
        "queued task did not stop immediately"
    );
    services
        .tasks
        .register("queue-next", "Next", CancelToken::new());
    entity.update(cx, |_, cx| cx.notify());
    polish::frames(handle, cx, 6).await?;
    click(handle, "stop-all-tasks", cx)?;
    ensure!(services.tasks.task("queue-next").unwrap().state == TaskState::Cancelled);
    completed.push("stop-all-cancels-visible-queue-and-requests-running-cleanup");
    polish::frames(handle, cx, 10).await?;
    ensure!(
        services.tasks.task("disk-copy").unwrap().state == TaskState::Cancelling,
        "blocked task disappeared before cleanup"
    );
    polish::capture(handle, "tasks-stopping", cx)?;
    completed.push("queue-stops-immediately-running-task-remains-until-cleanup");

    #[cfg(target_os = "macos")]
    recovery(handle, entity, root, completed, cx).await?;
    #[cfg(not(target_os = "macos"))]
    let _ = root;
    let pending = Relaunch::request()?;
    ensure!(pending.postponed && !updater::poll_pending_install()? && pending.calls() == 0);
    release.send(())?;
    wait(handle, entity, cx, "worker cleanup", |this| {
        this.services
            .tasks
            .task("disk-copy")
            .is_some_and(|task| task.state == TaskState::Cancelled)
    })
    .await?;
    // 使用生产状态轮询完成重启回调；重复轮询不得再次触发。
    wait(handle, entity, cx, "deferred installation", |_| {
        pending.calls() == 1
    })
    .await?;
    ensure!(!updater::poll_pending_install()? && pending.calls() == 1);
    drop(pending);
    let idle = Relaunch::request()?;
    ensure!(!idle.postponed && idle.calls() == 0);
    drop(idle);
    ensure!(!updater::installation_pending());
    completed.push("sparkle-resumes-once-after-worker-cleanup-and-does-not-delay-idle-relaunch");
    handle.update(cx, |_, window, cx| {
        window.resize(size(px(900.), px(700.)));
        entity.update(cx, |this, cx| {
            this.page = Page::Files;
            this.set_setting("mode", json!("dark"), cx);
            for index in 0..20 {
                this.services.tasks.register(
                    format!("many-{index:02}"),
                    format!("复制项目 {} · 长名称目录", index + 1),
                    CancelToken::new(),
                );
            }
            this.task_panel_scroll.set_offset(Point::default());
            this.set_task_panel(true, cx);
        });
    })?;
    polish::frames(handle, cx, 20).await?;
    let area = settings_controls::bounds(handle, "active-tasks-scroll")?;
    ensure!(
        settings_controls::bounds(handle, "active-tasks-panel")?.size == resized.size,
        "reopening tasks forgot the resized panel"
    );
    ensure!(
        area.size.height < resized.size.height && area.bottom() <= px(700.),
        "many tasks stretched panel"
    );
    zoom::scroll(
        handle,
        area.center(),
        ScrollDelta::Pixels(point(px(0.), px(-5000.))),
        false,
        cx,
    )?;
    polish::frames(handle, cx, 8).await?;
    // 面板可缩小到不足以同时展示最近完成和最后一个运行中任务。
    let last = settings_controls::bounds(handle, "stop-task:many-19")?;
    if last.center().y < area.top() {
        zoom::scroll(
            handle,
            area.center(),
            ScrollDelta::Pixels(point(px(0.), area.center().y - last.center().y)),
            false,
            cx,
        )?;
        polish::frames(handle, cx, 5).await?;
    }
    let last = settings_controls::bounds(handle, "stop-task:many-19")?;
    ensure!(area.contains(&last.center()), "could not reach last task");
    polish::capture(handle, "tasks-many-dark", cx)?;
    click(handle, "stop-task:many-19", cx)?;
    ensure!(
        services.tasks.task("many-19").unwrap().state == TaskState::Cancelled,
        "scrolled stop used wrong id"
    );
    services.tasks.cancel_all();
    click(handle, "close-tasks", cx)?;
    polish::frames(handle, cx, 6).await?;
    ensure!(
        inspect(handle, entity, cx, |this, window, _| !this.task_panel_open
            && this.focus.is_focused(window))?,
        "closing the tasks popover did not return keyboard focus to the file area"
    );
    key(handle, "cmd-,", cx)?;
    ensure!(
        entity.read_with(cx, |this, _| this.page == Page::Settings),
        "Cmd-, could not open settings after closing tasks"
    );
    polish::frames(handle, cx, 20).await?;
    polish::capture(handle, "settings-muted-back", cx)?;
    click(handle, "settings-back-to-files", cx)?;
    polish::frames(handle, cx, 10).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.page == Page::Files)?,
        "back to files failed"
    );
    completed.push("twenty-tasks-scroll-dark-narrow-and-muted-settings-back");
    Ok(())
}

#[cfg(target_os = "macos")]
async fn recovery(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    use aether_platform::volumes::{self, VolumeInfo};
    struct Capture;
    impl Drop for Capture {
        fn drop(&mut self) {
            let _ = volumes::testing::finish_capture();
        }
    }
    let volume = VolumeInfo {
        name: "归档磁盘（测试）".into(),
        path: "/Volumes/Aether-task-fixture".into(),
        filesystem: "apfs".into(),
        total_bytes: 10000,
        available_bytes: 5000,
        read_only: false,
        is_root: false,
        is_external: true,
        can_eject: true,
        mount_source: "/dev/disk999s1".into(),
        mount_identity: Some(aether_core::ObjectIdentity::read(root)?),
        eject_uuid: Some("fixture-uuid".into()),
    };
    // 普通弹出不代表能强制恢复整盘。不能先显示无效按钮，更不能等停掉任务后才发现缺少身份。
    for (external, uuid) in [(false, Some("image")), (true, None)] {
        let mut unavailable = volume.clone();
        unavailable.is_external = external;
        unavailable.eject_uuid = uuid.map(str::to_owned);
        entity.update(cx, |this, cx| {
            this.volumes = vec![unavailable];
            cx.notify();
        });
        polish::frames(handle, cx, 4).await?;
        ensure!(
            !plugin_rows::present(handle, "recover-task:disk-copy", cx)?,
            "disk recovery offered for an ineligible volume: external={external}, uuid={uuid:?}"
        );
    }
    completed.push("no-force-recovery-for-images-or-external-disks-without-identity");
    volumes::testing::start_capture(vec![volume.clone()]);
    let _capture = Capture;
    entity.update(cx, |this, cx| {
        this.volumes = vec![volume.clone()];
        cx.notify();
    });
    polish::frames(handle, cx, 10).await?;
    click(handle, "recover-task:disk-copy", cx)?;
    polish::frames(handle, cx, 20).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.dialog
            == Some(Dialog::EjectVolume)
            && this.force_volume_eject)?,
        "missing force-eject confirmation"
    );
    polish::capture(handle, "tasks-recovery-confirm", cx)?;
    key(handle, "escape", cx)?;
    polish::frames(handle, cx, 10).await?;
    ensure!(
        volumes::testing::finish_capture().is_empty(),
        "cancel dispatched ejection"
    );
    let mut replacement = volume.clone();
    replacement.eject_uuid = Some("replacement".into());
    volumes::testing::start_capture(vec![replacement]);
    click(handle, "transfer-manager", cx)?;
    polish::frames(handle, cx, 8).await?;
    click(handle, "recover-task:disk-copy", cx)?;
    polish::frames(handle, cx, 15).await?;
    click(handle, "dialog-confirm", cx)?;
    wait(handle, entity, cx, "replaced volume refused", |this| {
        !this.dialog_busy && this.dialog_error.is_some()
    })
    .await?;
    ensure!(
        volumes::testing::finish_capture().is_empty(),
        "replacement disk was ejected"
    );
    key(handle, "escape", cx)?;
    polish::frames(handle, cx, 10).await?;
    volumes::testing::start_capture(vec![volume.clone()]);
    click(handle, "transfer-manager", cx)?;
    polish::frames(handle, cx, 8).await?;
    click(handle, "recover-task:disk-copy", cx)?;
    polish::frames(handle, cx, 15).await?;
    click(handle, "dialog-confirm", cx)?;
    wait(handle, entity, cx, "confirmed recovery", |this| {
        this.dialog.is_none()
    })
    .await?;
    ensure!(
        volumes::testing::finish_capture() == vec![volume.path],
        "force eject did not dispatch exactly once"
    );
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .services
            .tasks
            .task("disk-copy")
            .unwrap()
            .state
            == TaskState::Cancelling)?,
        "ejection falsely marked worker stopped"
    );
    completed.push("force-recovery-confirm-cancel-replacement-and-no-false-task-completion");
    Ok(())
}
