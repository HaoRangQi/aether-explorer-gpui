use super::*;
use crate::{
    state::{directory_delivery::UI_SLICE_LIMIT, projection::Sort},
    ui_test::responsiveness,
    views::tabs::ns_view,
};
use aether_core::RequestKey;
use aether_platform::window_drag::{self as native, ScreenRect};
use std::{cell::Cell, rc::Rc};
use tokio::sync::oneshot;

#[cfg(feature = "ui-profiler")]
mod journal;

const COUNTS: [usize; 3] = [1_000, 10_000, 100_000];
const REPROJECT_STRESS_THRESHOLD: usize = 25_000;
const FRAME_STATE_GAP_MS: f64 = 50.;

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&'static str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let journal_enabled = std::env::var("AETHER_UI_DIRECTORY_JOURNAL").as_deref() == Ok("1");
    ensure!(
        !journal_enabled || cfg!(feature = "ui-profiler"),
        "AETHER_UI_DIRECTORY_JOURNAL=1 requires the ui-profiler feature"
    );
    wait(handle, entity, cx, "initial directory", |this| {
        this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    let direct = std::env::var("AETHER_UI_SCENARIO").as_deref() == Ok("directory-render");
    let settle_resize =
        direct || std::env::var("AETHER_UI_DIRECTORY_SETTLED_VIEWPORT").as_deref() == Ok("1");
    if direct {
        ensure!(
            crate::ui_test::is_running_smoke(),
            "direct drawing requires a hidden window"
        );
        ensure!(
            std::env::var("AETHER_UI_DIRECTORY_FRAME_STATE").as_deref() != Ok("1"),
            "native frame snapshots require directory-responsiveness"
        );
        toolbar_layout::resize_to(handle, 900., 600., cx).await?;
    } else {
        handle.update(cx, |_, window, _| -> Result<()> {
            let view = ns_view(window).context("missing native window")?;
            let frame = unsafe {
                let original = native::view_geometry(view)?.frame;
                native::set_frame(
                    view,
                    ScreenRect {
                        x: original.x,
                        y: original.y,
                        width: 900.,
                        height: 600.,
                    },
                )?;
                native::view_geometry(view)?.frame
            };
            ensure!(
                (frame.width, frame.height) == (900., 600.),
                "unexpected native frame: {frame:?}"
            );
            Ok(())
        })??;
    }
    if !direct && settle_resize {
        // 原生窗口已缩放时，队列中仍可能有一个旧尺寸的绘制回调。
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            let (send, receive) = oneshot::channel();
            handle.update(cx, |_, window, _| {
                window.on_next_frame(move |window, _| {
                    let _ = send.send(window.viewport_size());
                });
            })?;
            let viewport = tokio::select! {
                value = receive => value.context("resize frame callback dropped")?,
                _ = cx.background_executor().timer(deadline.saturating_duration_since(Instant::now())) =>
                    anyhow::bail!("no settled native callback after resizing the fixture window"),
            };
            if viewport == size(px(900.), px(600.)) {
                break;
            }
            ensure!(
                Instant::now() < deadline,
                "viewport never settled: {viewport:?}"
            );
        }
    }

    // 显式给定已有夹具时只读取，便于在同一批文件上对照调度策略。
    let existing = std::env::var_os("AETHER_UI_DIRECTORY_FIXTURES").map(PathBuf::from);
    let fixture_root = existing
        .clone()
        .unwrap_or_else(|| root.with_extension("directories"));
    let paths = COUNTS.map(|count| fixture_root.join(format!("files-{count}")));
    let cache_conditions = if existing.is_some() {
        "Pre-existing empty local fixture files. No cache flush. Grid revisits the same directories after list."
    } else {
        let fixtures = paths.clone();
        let services = inspect(handle, entity, cx, |this, _, _| this.services.clone())?;
        services
            .runtime
            .spawn_blocking(move || -> Result<()> {
                std::fs::create_dir(fixture_root)?;
                for (count, path) in COUNTS.into_iter().zip(fixtures) {
                    std::fs::create_dir(&path)?;
                    for index in 0..count {
                        let extension = if index % 11 == 0 { "jpg" } else { "txt" };
                        std::fs::File::create(path.join(format!("item-{index:06}.{extension}")))?;
                    }
                }
                Ok(())
            })
            .await??;
        "New empty local files. No cache flush. Grid revisits the directories used by list."
    };

    let preview = std::env::var("AETHER_UI_DIRECTORY_PREVIEW").as_deref() == Ok("1");
    // 900 点宽时详情和侧栏不能共存。按真实用法收起侧栏，保持文件区有可滚动空间。
    if preview && entity.read_with(cx, |this, _| this.sidebar_visible) {
        click(handle, "toggle-sidebar", cx)?;
    }
    if preview != entity.read_with(cx, |this, _| this.show_preview) {
        key(handle, "cmd-i", cx)?;
        polish::frames(handle, cx, 12).await?;
    }
    ensure!(entity.read_with(cx, |this, _| this.show_preview == preview));
    let mut samples = Vec::new();
    for mode in [ViewMode::List, ViewMode::Grid] {
        for (count, path) in COUNTS.into_iter().zip(&paths) {
            samples.push(measure(handle, entity, mode, count, path, direct, cx).await?);
            completed.push(if direct {
                "directory-render-sample"
            } else {
                "directory-responsiveness-sample"
            });
        }
    }
    let report = json!({
        "scenario": if direct { "directory-render" } else { "directory-responsiveness" }, "native_window_points": [900, 600],
        "native_frame_loop": !direct, "preview": preview,
        "sidebar": entity.read_with(cx, |this, _| this.sidebar_visible),
        "architecture": std::env::consts::ARCH, "os": std::env::consts::OS,
        "debug_assertions": cfg!(debug_assertions), "ui_slice_limit": UI_SLICE_LIMIT,
        "reproject_stress": std::env::var("AETHER_UI_DIRECTORY_REPROJECT").as_deref() == Ok("1"),
        "heartbeat_enabled": std::env::var("AETHER_UI_DIRECTORY_HEARTBEAT").as_deref() == Ok("1")
            || std::env::var("AETHER_UI_DIRECTORY_FRAME_STATE").as_deref() == Ok("1")
            || journal_enabled,
        "heartbeat_timing": "When enabled, record the foreground task after navigation, each existing 1 ms input/stress polling iteration, entry into the final-frame wait, and subsequent 8 ms timer wakes. No redraw or extra input is requested. Intervals include timer and foreground scheduling delay.",
        "journal_enabled": journal_enabled,
        "resize_settled_before_navigation": settle_resize,
        "journal_timing": "Optional GPUI foreground journal. Begin tracing and collecting before each navigation, yield the foreground task once after the final frame, then drain entries and restore the previous trace setting. Times are signed milliseconds from the same navigation Instant; all View events and journal discontinuities are retained.",
        "frame_state_enabled": std::env::var("AETHER_UI_DIRECTORY_FRAME_STATE").as_deref() == Ok("1"),
        "frame_state_timing": "Optional read-only App::debug_state snapshots after navigation, when a callback has been absent for at least 50 ms, on recovery, and at completion. Capture cost is recorded separately; reading state may affect scheduling.",
        "cache_conditions": cache_conditions,
        "timing": if direct {
            "Hidden GPUI draws requested at 16 ms timer intervals, including foreground scheduling and draw time. Actual visible row bounds are required. These are not display callbacks or hardware frame times."
        } else {
            "Milliseconds from navigation. Scan end includes bounded channel backpressure. Final paint is the first paint with the full sorted snapshot, including a snapshot retained during watcher refresh. It is measured at the GPUI file viewport with intersecting row bounds. Native on_next_frame ticks run through the first tick after that paint. The initial wait is separate."
        },
        "input": "At 100k, the first accepted nonempty slice makes Cmd-L eligible. The runner dispatches through the window during the read and checks editor focus. The dispatch and focus timestamps share the navigation clock.",
        "measurements": samples
    });
    let output = std::env::args_os()
        .skip_while(|arg| arg != "--ui-smoke")
        .nth(1)
        .map(PathBuf::from)
        .context("missing smoke report path")?;
    if let Some(parent) = output.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let stem = output
        .file_stem()
        .context("missing report filename")?
        .to_string_lossy();
    std::fs::write(
        output.with_file_name(format!("{stem}-measurements.json")),
        serde_json::to_vec_pretty(&report)?,
    )?;
    completed.push(if direct {
        "900x600-direct-list-grid-with-final-paint-and-loading-input"
    } else {
        "900x600-native-list-grid-with-final-paint-and-loading-input"
    });
    Ok(())
}

async fn measure(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    mode: ViewMode,
    count: usize,
    path: &Path,
    direct: bool,
    cx: &mut AsyncApp,
) -> Result<serde_json::Value> {
    let reproject_stress =
        count == 100_000 && std::env::var("AETHER_UI_DIRECTORY_REPROJECT").as_deref() == Ok("1");
    let frame_state_enabled =
        std::env::var("AETHER_UI_DIRECTORY_FRAME_STATE").as_deref() == Ok("1");
    let journal_enabled = std::env::var("AETHER_UI_DIRECTORY_JOURNAL").as_deref() == Ok("1");
    let heartbeat_enabled = frame_state_enabled
        || journal_enabled
        || std::env::var("AETHER_UI_DIRECTORY_HEARTBEAT").as_deref() == Ok("1");
    let mut frame_state = frame_state_enabled.then(FrameStateProbe::default);
    #[cfg(feature = "ui-profiler")]
    let journal = journal_enabled.then(|| journal::Capture::begin(handle.window_id().as_u64(), cx));
    #[cfg(feature = "ui-profiler")]
    if std::env::var("AETHER_UI_DIRECTORY_CPU").as_deref() == Ok("1") {
        super::super::phase_timing::begin();
    }
    let (complete, result) = oneshot::channel();
    let (started, original_sort, original_descending, navigation_unix_ms) =
        handle.update(cx, |_, window, cx| {
            entity.update(cx, |this, cx| -> Result<_> {
                this.set_view(mode, cx);
                this.focus.focus(window, cx);
                let original_sort = this.tab().browser().sort;
                let original_descending = this.tab().browser().descending;
                let navigation_unix_ms = if heartbeat_enabled {
                    Some(
                        SystemTime::now()
                            .duration_since(UNIX_EPOCH)
                            .context("system clock is before the UNIX epoch")?
                            .as_secs_f64()
                            * 1000.,
                    )
                } else {
                    None
                };
                let started = Instant::now();
                responsiveness::begin(started, count, path);
                if direct {
                    // 隐藏窗口没有可靠的显示器回调。用单独的时钟驱动真实绘制，不冒充原生帧。
                    window
                        .spawn(cx, async move |cx| {
                            let mut samples = Vec::new();
                            loop {
                                cx.background_executor()
                                    .timer(Duration::from_millis(16))
                                    .await;
                                if complete.is_closed()
                                    || cx.update(|window, cx| window.draw(cx).clear(cx)).is_err()
                                {
                                    break;
                                }
                                samples.push(started.elapsed().as_secs_f64() * 1000.);
                                if samples.len() >= 2 && responsiveness::final_paint_ms().is_some()
                                {
                                    let _ = complete.send(samples);
                                    break;
                                }
                            }
                        })
                        .detach();
                } else {
                    sample_next_frame(
                        window,
                        started,
                        Vec::new(),
                        complete,
                        frame_state
                            .as_ref()
                            .map(|probe| probe.last_callback_ms.clone()),
                    );
                }
                this.navigate(aether_core::Location::Local(path.to_owned()), window, cx);
                Ok((
                    started,
                    original_sort,
                    original_descending,
                    navigation_unix_ms,
                ))
            })
        })??;

    let mut heartbeat_elapsed_ms = Vec::new();
    if heartbeat_enabled {
        heartbeat_elapsed_ms.push(started.elapsed().as_secs_f64() * 1000.);
    }
    if let Some(probe) = &mut frame_state {
        probe.capture(handle, started, "navigation", cx)?;
    }
    let mut input = None;
    let input_required = count == 100_000;
    let mut reproject_injected = false;
    while input_required && input.is_none() || reproject_stress && !reproject_injected {
        ensure!(
            started.elapsed() < Duration::from_secs(120),
            "{mode:?}/{count}: timed out waiting for an active read: {}",
            responsiveness::milestones()
        );
        if heartbeat_enabled {
            heartbeat_elapsed_ms.push(started.elapsed().as_secs_f64() * 1000.);
        }
        if let Some(probe) = &mut frame_state {
            probe.observe(handle, started, cx)?;
        }
        if input_required
            && input.is_none()
            && let Some(ready_ms) = responsiveness::first_batch_ms()
        {
            let stroke = Keystroke::parse("cmd-l")?;
            let (dispatched_ms, entries) = handle.update(cx, |_, window, cx| -> Result<_> {
                let pane = entity.read(cx).tab().pane();
                let entries = pane.entries.len();
                ensure!(
                    pane.loading == LoadState::Loading && (1..count).contains(&entries),
                    "{mode:?}/{count}: input missed the streaming read (state {:?}, {entries} delivered, first slice at {ready_ms:.3} ms)",
                    pane.loading
                );
                let dispatched_ms = started.elapsed().as_secs_f64() * 1000.;
                window.dispatch_keystroke(stroke, cx);
                Ok((dispatched_ms, entries))
            })??;
            ensure!(
                inspect(handle, entity, cx, |this, window, cx| this.path_editing
                    && this.path_input.focus_handle(cx).is_focused(window))?,
                "Cmd-L did not focus the path editor"
            );
            input = Some((
                ready_ms,
                dispatched_ms,
                started.elapsed().as_secs_f64() * 1000.,
                entries,
            ));
        }

        if reproject_stress && !reproject_injected {
            let (loading, entries) = inspect(handle, entity, cx, |this, _, _| {
                (
                    this.tab().pane().loading.clone(),
                    this.tab().pane().entries.len(),
                )
            })?;
            if loading == LoadState::Loading && entries >= REPROJECT_STRESS_THRESHOLD {
                ensure!(
                    entries < count,
                    "stress query missed the active directory scan"
                );
                handle.update(cx, |_, _, cx| -> Result<()> {
                    entity.update(cx, |this, cx| -> Result<()> {
                        let tab = this.tab();
                        let pane = tab.pane();
                        let request = RequestKey {
                            tab_id: tab.id,
                            pane_id: pane.id,
                            generation: pane.generation,
                        };
                        let entries = pane.entries.len();
                        ensure!(
                            pane.loading == LoadState::Loading
                                && (REPROJECT_STRESS_THRESHOLD..count).contains(&entries),
                            "stress query was no longer injected during the active scan"
                        );
                        responsiveness::reproject_injected(request, entries);

                        // 直接重算以保留 native frame 采样，同时避免测试输入改变 UI 焦点。
                        this.tab_mut().browser_mut().query = "item-".into();
                        this.reproject(cx);
                        this.cycle_sort(Sort::Size, cx);
                        this.tab_mut().browser_mut().sort = original_sort;
                        this.tab_mut().browser_mut().descending = original_descending;
                        this.reproject(cx);
                        Ok(())
                    })?;
                    Ok(())
                })??;
                reproject_injected = true;
            } else if loading != LoadState::Loading {
                anyhow::bail!(
                    "{mode:?}/{count}: scan finished before the stress query could be injected; entries={entries}"
                );
            }
        }

        if input_required && input.is_none() || reproject_stress && !reproject_injected {
            cx.background_executor()
                .timer(Duration::from_millis(1))
                .await;
        }
    }

    let frames = if heartbeat_enabled {
        let mut result = result;
        let timeout = cx.background_executor().timer(Duration::from_secs(120));
        tokio::pin!(timeout);
        // 补记进入最终帧等待的时刻，前面的输入轮询也使用同一导航时钟。
        heartbeat_elapsed_ms.push(started.elapsed().as_secs_f64() * 1000.);
        loop {
            tokio::select! {
                result = &mut result => break result.context("native frame sampling stopped")?,
                _ = &mut timeout =>
                    anyhow::bail!("{mode:?}/{count}: {}", responsiveness::milestones()),
                _ = cx.background_executor().timer(Duration::from_millis(8)) => {
                    heartbeat_elapsed_ms.push(started.elapsed().as_secs_f64() * 1000.);
                    if let Some(probe) = &mut frame_state {
                        probe.observe(handle, started, cx)?;
                    }
                },
            }
        }
    } else {
        tokio::select! {
            result = result => result.context("native frame sampling stopped")?,
            _ = cx.background_executor().timer(Duration::from_secs(120)) =>
                anyhow::bail!("{mode:?}/{count}: {}", responsiveness::milestones()),
        }
    };
    let s = responsiveness::finish();
    #[cfg(feature = "ui-profiler")]
    let root_phases = super::super::phase_timing::finish(started);
    #[cfg(not(feature = "ui-profiler"))]
    let root_phases = serde_json::Value::Null;
    if let Some(probe) = &mut frame_state {
        probe.capture(handle, started, "completed", cx)?;
    }
    #[cfg(feature = "ui-profiler")]
    let foreground_journal = match journal {
        Some(journal) => Some(journal.finish(started).await),
        None => None,
    };
    #[cfg(not(feature = "ui-profiler"))]
    let foreground_journal: Option<serde_json::Value> = None;
    let intervals: Vec<_> = frames.windows(2).map(|p| p[1] - p[0]).collect();
    let heartbeat_intervals: Vec<_> = heartbeat_elapsed_ms
        .windows(2)
        .map(|pair| pair[1] - pair[0])
        .collect();
    ensure!(
        s.delivered_entries == count && s.largest_batch <= UI_SLICE_LIMIT && !s.slice_ms.is_empty(),
        "{mode:?}/{count}: incomplete or oversized delivery"
    );
    ensure!(
        s.first_batch_ms.is_some()
            && s.scan_finished_ms.is_some()
            && s.first_paint_ms.is_some()
            && s.committed_ms.is_some()
            && s.delivered_ms.is_some()
            && !intervals.is_empty(),
        "{mode:?}/{count}: incomplete timings"
    );
    if reproject_stress {
        ensure!(
            s.reproject_injected_entries.len() == 1
                && (REPROJECT_STRESS_THRESHOLD..count).contains(&s.reproject_injected_entries[0]),
            "{mode:?}/{count}: missing in-scan reproject injection record: {:?}",
            s.reproject_injected_entries
        );
    }
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            let pane = this.tab().pane();
            matches!(pane.loading, LoadState::Ready | LoadState::Loading)
                && pane.entries.len() == count
                && pane.projected.indices.len() == count
                && pane.entries[pane.projected.indices[0]].display_name == "item-000000.jpg"
                && pane.projected.indices.windows(2).all(|pair| {
                    pane.entries[pair[0]].display_name <= pane.entries[pair[1]].display_name
                })
        })?,
        "{mode:?}/{count}: wrong final listing"
    );
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            let first = &this.tab().pane().projected.keys[0];
            this.pointer
                .rows
                .borrow()
                .get(&(this.tab().pane().id, first.clone()))
                .is_some_and(|row| this.pointer.viewport.borrow().intersects(row))
        })?,
        "{mode:?}/{count}: top of the sorted directory is outside the viewport"
    );
    let scroll = if std::env::var("AETHER_UI_DIRECTORY_SCROLL").as_deref() == Ok("1") {
        Some(measure_scroll(handle, entity, 0, cx).await?)
    } else {
        None
    };
    let selected_scroll = if count == 100_000
        && std::env::var("AETHER_UI_DIRECTORY_SCROLL_ALL").as_deref() == Ok("1")
    {
        let report = measure_scroll(handle, entity, count, cx).await?;
        if mode == ViewMode::List {
            // 网格会重访同一目录，离开前清空列表选区，避免恢复的选区污染空选基线。
            key(handle, "cmd-shift-a", cx)?;
            ensure!(
                inspect(handle, entity, cx, |this, _, _| this
                    .tab()
                    .pane()
                    .selection
                    .selected
                    .is_empty())?,
                "could not clear list selection before revisiting as grid"
            );
        }
        Some(report)
    } else {
        None
    };
    let mut sample = json!({
        "scroll": scroll,
        "selected_scroll": selected_scroll,
        "entries": count, "mode": if mode == ViewMode::List { "list" } else { "grid" },
        "navigation_unix_ms": navigation_unix_ms,
        "first_batch_ms": s.first_batch_ms, "first_nonempty_paint_ms": s.first_paint_ms,
        "scan_finished_ms": s.scan_finished_ms, "terminal_delivered_ms": s.delivered_ms,
        "projection_committed_ms": s.committed_ms, "final_projection_paint_ms": s.final_paint_ms, "trailing_refreshes": s.refreshes,
        "input_due_to_focus_ms": input.map(|(ready, _, focused, _)| focused - ready),
        "input_dispatch_to_focus_ms": input.map(|(_, dispatched, focused, _)| focused - dispatched),
        "input_dispatched_ms": input.map(|(_, dispatched, _, _)| dispatched),
        "input_delivered_entries": input.map(|(_, _, _, entries)| entries),
        "largest_batch_entries": s.largest_batch,
        "reproject_injected_entries": s.reproject_injected_entries,
        "reproject_injection_count": s.reproject_injected_entries.len(),
        "shared_append_prefixes": s.shared_append_prefixes,
        "shared_append_count": s.shared_append_prefixes.len(),
        "shared_append_max_prefix": s.shared_append_prefixes.iter().copied().max(),
        "ui_slice_count": s.slice_ms.len(), "ui_slice_ms": distribution(&s.slice_ms),
        "heartbeat_elapsed_ms": heartbeat_elapsed_ms,
        "heartbeat_interval_ms": distribution(&heartbeat_intervals),
        "frame_states": frame_state.map(|probe| probe.snapshots),
        "foreground_journal": foreground_journal,
        "root_phases": root_phases,
        "foreground_jobs": s.foreground_jobs.iter().map(|job| json!({
            "name": job.name, "started_ms": job.started_ms, "duration_ms": job.duration_ms,
        })).collect::<Vec<_>>(),
        "ui_slice_elapsed_ms": s.slice_ms,
    });
    if direct {
        sample["direct_draw_elapsed_ms"] = json!(frames);
        sample["direct_draw_interval_ms"] = distribution(&intervals);
    } else {
        sample["native_frame_callback_count"] = json!(frames.len());
        sample["first_callback_ms"] = json!(frames[0]);
        sample["native_frame_interval_ms"] = distribution(&intervals);
        sample["native_frame_elapsed_ms"] = json!(frames);
    }
    Ok(sample)
}

// 单独测滚动，不把滚动、等待尾刷或校验时间混入首屏样本。每次派发后执行一次 GPUI 绘制。
async fn measure_scroll(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    selected: usize,
    cx: &mut AsyncApp,
) -> Result<serde_json::Value> {
    wait(
        handle,
        entity,
        cx,
        "directory scroll after refresh",
        |this| this.tab().pane().loading == LoadState::Ready,
    )
    .await?;
    let select_and_draw_ms = if selected > 0 {
        if inspect(handle, entity, cx, |this, _, _| this.path_editing)? {
            key(handle, "escape", cx)?;
        }
        handle.update(cx, |_, window, cx| {
            entity.read(cx).focus.clone().focus(window, cx);
            window.draw(cx).clear(cx);
        })?;
        let stroke = Keystroke::parse("cmd-a")?;
        let start = Instant::now();
        handle.update(cx, |_, window, cx| {
            window.dispatch_keystroke(stroke, cx);
            window.draw(cx).clear(cx);
        })?;
        Some(start.elapsed().as_secs_f64() * 1000.)
    } else {
        None
    };
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            let pane = this.tab().pane();
            pane.selection.selected.len() == selected
                && pane.selection_info().indices.len() == selected
        })?,
        "unexpected selection before scrolling: expected {selected}"
    );
    if selected > 1 && entity.read_with(cx, |this, _| this.show_preview) {
        let bounds = settings_controls::bounds(handle, "close-preview")?;
        ensure!(
            bounds.left() > px(0.) && bounds.right() <= px(900.),
            "preview not visible"
        );
        settings_controls::bounds(handle, "inspector-copy-to")?;
    }
    let position = inspect(handle, entity, cx, |this, _, _| {
        this.pointer.viewport.borrow().center()
    })?;
    polish::move_pointer(handle, position, cx)?;
    let mut samples = Vec::new();
    let mut previous = px(0.);
    for direction in [-1., 1.] {
        for _ in 0..24 {
            let start = Instant::now();
            handle.update(cx, |_, window, cx| {
                window.dispatch_event(
                    PlatformInput::Scroll(ScrollEvent {
                        position,
                        delta: ScrollDelta::Pixels(point(px(0.), px(96. * direction))),
                        touch_phase: TouchPhase::Moved,
                        ..Default::default()
                    }),
                    cx,
                );
                window.draw(cx).clear(cx);
            })?;
            samples.push(start.elapsed().as_secs_f64() * 1000.);
            let (offset, current) = inspect(handle, entity, cx, |this, _, _| {
                let pane = this.tab().pane();
                (pane.scroll_offset().y, pane.selection.selected.len())
            })?;
            ensure!(
                current == selected,
                "selection changed while scrolling: {selected} -> {current}"
            );
            ensure!(
                (offset - previous) * direction > px(0.),
                "wheel did not move the viewport: {previous:?} -> {offset:?}"
            );
            previous = offset;
            cx.background_executor()
                .timer(Duration::from_millis(16))
                .await;
        }
    }
    ensure!(
        previous.abs() < px(1.),
        "wheel did not return to the first row: {previous:?}"
    );
    Ok(json!({
        "selected": selected, "select_and_draw_ms": select_and_draw_ms,
        "dispatch_and_draw_ms": distribution(&samples), "samples_ms": samples
    }))
}

fn sample_next_frame(
    window: &mut Window,
    started: Instant,
    mut frames: Vec<f64>,
    complete: oneshot::Sender<Vec<f64>>,
    last_callback_ms: Option<Rc<Cell<f64>>>,
) {
    window.on_next_frame(move |window, _| {
        #[cfg(feature = "ui-profiler")]
        let _phase = super::super::phase_timing::Phase::begin("frame_callback");
        if complete.is_closed() {
            return;
        }
        let now = started.elapsed().as_secs_f64() * 1000.;
        frames.push(now);
        if let Some(last) = &last_callback_ms {
            last.set(now);
        }
        if frames.len() >= 2 && responsiveness::final_paint_ms().is_some() {
            let _ = complete.send(frames);
        } else {
            sample_next_frame(window, started, frames, complete, last_callback_ms);
        }
    });
}

#[derive(Default)]
struct FrameStateProbe {
    last_callback_ms: Rc<Cell<f64>>,
    stalled: bool,
    snapshots: Vec<serde_json::Value>,
}

impl FrameStateProbe {
    fn observe(
        &mut self,
        handle: AnyWindowHandle,
        started: Instant,
        cx: &mut AsyncApp,
    ) -> Result<()> {
        let stalled = started.elapsed().as_secs_f64() * 1000. - self.last_callback_ms.get()
            >= FRAME_STATE_GAP_MS;
        if stalled != self.stalled {
            self.capture(
                handle,
                started,
                if stalled { "callback-gap" } else { "recovered" },
                cx,
            )?;
            self.stalled = stalled;
        }
        Ok(())
    }

    fn capture(
        &mut self,
        handle: AnyWindowHandle,
        started: Instant,
        reason: &str,
        cx: &mut AsyncApp,
    ) -> Result<()> {
        let captured_at_ms = started.elapsed().as_secs_f64() * 1000.;
        let capture_started = Instant::now();
        // 必须在 window/entity update 之外读取，否则目标窗口只会返回 updating。
        let snapshot = cx.update(|app| app.debug_state());
        let capture_duration_ms = capture_started.elapsed().as_secs_f64() * 1000.;
        let window = snapshot["windows"]
            .as_array()
            .and_then(|windows| {
                windows
                    .iter()
                    .find(|w| w["id"] == handle.window_id().as_u64())
            })
            .context("frame-state probe could not find its native window")?;
        self.snapshots.push(json!({
            "reason": reason, "captured_at_ms": captured_at_ms,
            "capture_duration_ms": capture_duration_ms,
            "last_callback_ms": self.last_callback_ms.get(),
            "platform": snapshot["platform"], "window": window,
        }));
        Ok(())
    }
}

fn distribution(values: &[f64]) -> serde_json::Value {
    if values.is_empty() {
        return serde_json::Value::Null;
    }
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    let percentile = |p: usize| sorted[(sorted.len() * p).div_ceil(100) - 1];
    json!({"p50": percentile(50), "p95": percentile(95), "p99": percentile(99), "max": sorted.last()})
}
