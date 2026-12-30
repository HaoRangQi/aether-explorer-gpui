//! 用两个真实路径模拟离线与同路径重接，验证失败栏不会干扰其他窗格。
use super::*;
use aether_core::Location;

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&'static str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "files", |this| {
        this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    let mounts = root.with_extension("mounts");
    let mounted = mounts.join("Drive");
    let offline = mounts.join("Offline");
    let old = mounts.join("Previous");
    std::fs::create_dir(&mounts)?;
    std::fs::create_dir(&mounted)?;
    std::fs::write(mounted.join("original.txt"), "old")?;
    click(handle, "pane-layout-trigger", cx)?;
    click(handle, ("pane-layout", 3usize), cx)?;
    wait(handle, entity, cx, "four panes", |this| {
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
    click(handle, ("dual-pane-header", 1usize), cx)?;
    go(handle, entity, &mounted, cx).await?;
    check_files(handle, entity, &["original.txt"], cx)?;
    let previous = entity.read_with(cx, |this, _| this.tab().panes[1].watcher_cancel.clone());
    std::fs::rename(&mounted, &old)?;
    // 监听器刷新先保留旧快照；一旦目录本身消失，不得继续让旧文件参与操作。
    entity.update(cx, |this, cx| this.request_watcher_refresh_for_test(1, cx));
    wait(handle, entity, cx, "disconnected path", |this| {
        let pane = &this.tab().panes[1];
        matches!(pane.loading, LoadState::Failed(_))
            && pane.entries.is_empty()
            && pane.projected.keys.is_empty()
            && pane.selection.targets().is_empty()
    })
    .await?;
    click(handle, ("dual-pane-header", 2usize), cx)?;
    handle.update(cx, |_, window, cx| {
        entity.update(cx, |this, cx| {
            this.navigate(Location::Local(offline.clone()), window, cx)
        });
    })?;
    wait(handle, entity, cx, "offline on first open", |this| {
        matches!(this.tab().panes[2].loading, LoadState::Failed(_))
    })
    .await?;
    toolbar_layout::resize_to(handle, 900., 600., cx).await?;
    polish::frames(handle, cx, 8).await?;
    polish::capture(handle, "disconnected", cx)?;
    ensure!(
        previous.is_cancelled()
            && entity.read_with(cx, |this, _| {
                !this.tab().panes[1].watching && !this.tab().panes[2].watching
            }),
        "a failed directory remained subscribed"
    );
    wait(
        handle,
        entity,
        cx,
        "only two live directory subscriptions",
        |this| this.services.watcher.subscription_count() == Some(2),
    )
    .await?;
    completed.push("failed-and-unavailable-directories-release-backend-subscriptions");
    for (index, path) in [(1usize, &mounted), (2usize, &offline)] {
        let action = settings_controls::bounds(handle, ("retry-directory", index))?;
        let visible = entity.read_with(cx, |this, _| this.pointer.panes.borrow()[&index]);
        ensure!(
            visible.contains(&action.origin)
                && action.bottom() <= visible.bottom()
                && action.right() <= visible.right(),
            "retry {index} outside its pane: {action:?} in {visible:?}"
        );
        std::fs::create_dir(path)?;
        std::fs::write(path.join("returned.txt"), b"reconnected")?;
        click(handle, ("retry-directory", index), cx)?;
        wait(handle, entity, cx, "reopened correct pane", |this| {
            let pane = &this.tab().panes[index];
            pane.loading == LoadState::Ready
                && pane.watching
                && pane.entries.len() == 1
                && pane.entries[0].display_name == "returned.txt"
                && this.services.watcher.subscription_count() == Some(2 + index)
        })
        .await?;
        if index == 1 {
            ensure!(entity.read_with(cx, |this, _| matches!(
                this.tab().panes[2].loading,
                LoadState::Failed(_)
            )));
        }
        let changed = format!("live-{index}.txt");
        std::fs::write(old.join(&changed), b"must not reappear")?;
        std::fs::write(path.join(&changed), b"new")?;
        wait(
            handle,
            entity,
            cx,
            "automatic refresh without another Cmd-R",
            |this| {
                let pane = &this.tab().panes[index];
                pane.loading == LoadState::Ready
                    && pane.entries.len() == 2
                    && pane
                        .entries
                        .iter()
                        .any(|entry| entry.path == path.join(&changed))
            },
        )
        .await?;
    }
    ensure!(entity.read_with(cx, |this, _| {
        let panes = &this.tab().panes;
        panes[0].selection.selected == preserved
            && [0, 3].iter().all(|&i| {
                panes[i].location == Location::Local(root.into())
                    && panes[i].loading == LoadState::Ready
            })
    }));
    polish::capture(handle, "reconnected", cx)?;
    completed.push("compact-pane-retry-rebinds-replaced-and-initially-missing-directories");
    completed
        .push("both-reconnected-panes-see-new-files-without-refresh-and-retain-other-selection");
    Ok(())
}
