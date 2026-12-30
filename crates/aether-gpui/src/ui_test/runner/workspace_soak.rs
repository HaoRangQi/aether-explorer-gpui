use super::*;
use crate::state::pane_layout::PaneLayout;
use aether_core::Location;

// 只在隔离的 macOS 冒烟程序中采样自身，RSS 包括系统缓存，不能单凭涨幅判定泄漏。
fn rss_kib() -> Result<u64> {
    let output = std::process::Command::new("/bin/ps")
        .args(["-o", "rss=", "-p", &std::process::id().to_string()])
        .output()?;
    ensure!(output.status.success(), "could not sample resident size");
    Ok(std::str::from_utf8(&output.stdout)?.trim().parse()?)
}

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&'static str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let cycles = std::env::var("AETHER_UI_SOAK_CYCLES").map_or(Ok(12), |s| s.parse::<usize>())?;
    ensure!((1..=1000).contains(&cycles), "expected 1..=1000 cycles");
    let panes = std::env::var("AETHER_UI_SOAK_PANES").map_or(Ok(2), |s| s.parse::<usize>())?;
    ensure!(matches!(panes, 2 | 4), "expected 2 or 4 panes");
    wait(handle, entity, cx, "initial files", ready).await?;
    let services = inspect(handle, entity, cx, |this, _, _| this.services.clone())?;
    let permits = || {
        [
            services.directory_slots.available_permits(),
            services.quick_size_slots.available_permits(),
            services.thumbnail_slots.available_permits(),
            services.operation_slots.available_permits(),
        ]
    };
    let receivers = || {
        [
            services.task_events.receiver_count(),
            services.plugin_events.receiver_count(),
            services.tray_events.receiver_count(),
        ]
    };
    let watches = || services.watcher.subscription_count();
    wait(handle, entity, cx, "main directory subscribed", |_| {
        watches() == Some(1)
    })
    .await?;
    polish::frames(handle, cx, 10).await?;
    let baseline = permits();
    let listeners = receivers();
    ensure!(
        listeners.iter().all(|n| *n > 0),
        "missing main window listeners"
    );
    let started = Instant::now();
    let mut samples = vec![
        json!({"cycle": 0, "idle_kib": rss_kib()?, "panes": panes, "listeners": listeners, "permits": baseline, "watchers": 1}),
    ];
    for cycle in 1..=cycles {
        key(handle, "cmd-shift-n", cx)?;
        let (other, view) = tab_windows::windows(cx)
            .into_iter()
            .find(|(candidate, _)| candidate.window_id() != handle.window_id())
            .context("missing second window")?;
        wait(other, &view, cx, "second window files", ready).await?;
        ensure!(
            receivers() == listeners.map(|n| n + 1),
            "second window missing listeners"
        );
        for path in [root, &root.join("destination"), root] {
            other.update(cx, |_, window, cx| {
                view.update(cx, |this, cx| {
                    this.new_tab(Location::Local(path.into()), window, cx);
                    if panes == 4 {
                        let shell = this.shell();
                        for pane in this.tab_mut().select_layout(shell, PaneLayout::Grid) {
                            this.load_pane(pane, cx);
                        }
                    } else {
                        this.toggle_dual(cx);
                    }
                })
            })?;
            wait(other, &view, cx, "loaded panes", |e| {
                e.tab().panes.len() == panes && ready(e)
            })
            .await?;
            if panes == 4 {
                click(other, ("side-tab-add", 3usize), cx)?;
                wait(other, &view, cx, "extra tab in D", |e| {
                    e.tab().panes.len() == 5 && ready(e)
                })
                .await?;
            }
        }
        for index in [1, 2, 3] {
            other.update(cx, |_, window, cx| {
                view.update(cx, |this, cx| {
                    this.activate_tab(index, window, cx);
                })
            })?;
            wait(other, &view, cx, "reactivated panes", |e| {
                e.tab().visible_browsers().len() == panes && ready(e)
            })
            .await?;
            if panes == 4 {
                click(other, ("side-tab", 3usize), cx)?;
                ensure!(view.read_with(cx, |this, _| this.tab().active_browser == 3));
                key(other, "cmd-4", cx)?;
                ensure!(view.read_with(cx, |this, _| this.tab().visible_browsers().len() == 1));
                key(other, "cmd-4", cx)?;
                ensure!(view.read_with(cx, |this, _| this.tab().visible_browsers().len() == 4));
            }
            for pane in (0..panes).rev() {
                click(other, ("dual-pane-header", pane), cx)?;
                ensure!(
                    inspect(other, &view, cx, |this, _, _| this.tab().active_pane())? == pane,
                    "pane focus did not follow header"
                );
            }
        }
        wait(other, &view, cx, "active panes subscribed", |_| {
            watches().is_some_and(|n| n > panes)
        })
        .await?;
        let busy = rss_kib()?;
        let tokens = inspect(other, &view, cx, |this, _, _| {
            this.tabs
                .iter()
                .flat_map(|tab| &tab.panes)
                .flat_map(|pane| [pane.cancel.clone(), pane.watcher_cancel.clone()])
                .collect::<Vec<_>>()
        })?;
        let weak = view.downgrade();
        other.update(cx, |_, window, _| window.remove_window())?;
        drop(view);
        wait(
            handle,
            entity,
            cx,
            "window, watchers and work slots released",
            |_| {
                weak.upgrade().is_none()
                    && tokens.iter().all(|t| t.is_cancelled())
                    && permits() == baseline
                    && watches() == Some(1)
            },
        )
        .await?;
        ensure!(
            tab_windows::windows(cx).len() == 1,
            "unexpected remaining windows"
        );
        key(handle, "cmd-l", cx)?;
        ensure!(
            inspect(handle, entity, cx, |this, window, cx| this
                .path_input
                .focus_handle(cx)
                .is_focused(window))?,
            "path input lost focus after closing another window"
        );
        key(handle, "escape", cx)?;
        polish::frames(handle, cx, 5).await?;
        let stale = super::super::BOUNDS.with(|all| {
            all.borrow()
                .keys()
                .filter(|(id, _)| *id == other.window_id())
                .count()
        });
        let live = receivers();
        ensure!(
            live == listeners && stale == 0,
            "cycle {cycle}: closed window left {stale} probes; event receivers {live:?}, expected {listeners:?}"
        );
        samples.push(json!({"cycle": cycle, "seconds": started.elapsed().as_secs_f32(), "open_kib": busy, "idle_kib": rss_kib()?, "listeners": live, "stale_probes": stale, "tokens": tokens.len(), "watchers": watches(), "permits": permits()}));
    }
    std::fs::write(
        root.join("workspace-resources.json"),
        serde_json::to_vec_pretty(&samples)?,
    )?;
    completed.push("repeated-window-tab-pane-switch-releases-views-watchers-and-worker-slots");
    completed.push("path-focus-after-closing-second-window");
    completed.push("event-subscriptions-and-window-probes-return-to-baseline");
    completed.push("backend-directory-subscriptions-return-to-one");
    if panes == 4 {
        completed.push("quad-layout-with-independent-side-tabs-survives-focus-and-reopen");
    }
    Ok(())
}

fn ready(this: &Explorer) -> bool {
    this.tab()
        .panes
        .iter()
        .all(|p| p.loading == LoadState::Ready)
}
