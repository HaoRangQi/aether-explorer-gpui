use gpui_kit::{
    AsyncApp,
    profiler::{
        self, FrameTiming, PresentTiming,
        journal::{
            ForegroundEvent, ForegroundJournalCollector, ForegroundJournalEntry, FrameStateChange,
            IntervalBoundary,
        },
    },
};
use serde_json::{Value, json};
use std::{
    future::poll_fn,
    task::Poll,
    time::{Duration, Instant},
};

pub(super) struct Capture {
    trace: TraceGuard,
    collector: ForegroundJournalCollector,
    window_id: u64,
}

impl Capture {
    pub(super) fn begin(window_id: u64, cx: &AsyncApp) -> Self {
        let trace = TraceGuard::new();
        let collector = cx.update(|app| app.foreground_journal().collector());
        Self {
            trace,
            collector,
            window_id,
        }
    }

    pub(super) async fn finish(mut self, started: Instant) -> Value {
        let yield_started_ms = offset_ms(started, Instant::now());
        // 让当前 poll 正常返回，GPUI 才能记录包住最终帧等待的 TaskPoll。
        let mut yielded = false;
        poll_fn(|cx| {
            if std::mem::replace(&mut yielded, true) {
                Poll::Ready(())
            } else {
                cx.waker().wake_by_ref();
                Poll::Pending
            }
        })
        .await;
        let drain_started = Instant::now();
        let drained = self.collector.collect_unseen();
        let drain_duration_ms = duration_ms(drain_started.elapsed());
        let drained_at_ms = offset_ms(started, drain_started);
        let entries = drained
            .entries
            .into_iter()
            .map(|entry| entry_json(started, entry))
            .collect::<Vec<_>>();
        json!({
            "window_id": self.window_id,
            "previous_trace_enabled": self.trace.previous,
            "post_frame_yield_started_ms": yield_started_ms,
            "drained_at_ms": drained_at_ms,
            "drain_duration_ms": drain_duration_ms,
            "lost": drained.lost,
            "view_events": "all journal View entries; no additional filtering",
            "upstream_view_floor_ms": duration_ms(profiler::VIEW_TIMING_FLOOR),
            "upstream_small_poll_floor_ms": duration_ms(profiler::journal::TASK_POLL_FLOOR),
            "entry_order": "completion order; enclosing TaskPoll can be recorded after events it contains",
            "occupancy": "TaskPoll, Draw, View and Present can nest; durations across event kinds are not additive",
            "clock": "Native macOS scheduler Instant is std::time::Instant via web-time. Signed offsets use the navigation Instant; negative pre-navigation timestamps are preserved.",
            "signal_timing": "On the Metal path signal_at is CPU entry into metal_frame, before its window lock and GPUI callback; it is not a hardware vsync or GPU-ready timestamp.",
            "entries": entries,
        })
    }
}

struct TraceGuard {
    previous: bool,
}

impl TraceGuard {
    fn new() -> Self {
        // setter 返回是否改变开关，避免把活动 trace scope 误当作原开关状态。
        let previous = !profiler::set_trace_enabled(true);
        Self { previous }
    }
}

impl Drop for TraceGuard {
    fn drop(&mut self) {
        profiler::set_trace_enabled(self.previous);
    }
}

fn duration_ms(duration: Duration) -> f64 {
    duration.as_secs_f64() * 1000.
}

fn offset_ms(started: Instant, timestamp: Instant) -> f64 {
    // 原生 scheduler 的 Instant 直接重导出 std::time::Instant，无需另建时钟锚点。
    match timestamp.checked_duration_since(started) {
        Some(duration) => duration_ms(duration),
        None => -duration_ms(started.duration_since(timestamp)),
    }
}

fn draw_json(started: Instant, frame: FrameTiming) -> Value {
    json!({
        "window_id": frame.window_id.as_u64(),
        "start_ms": offset_ms(started, frame.draw_start),
        "end_ms": offset_ms(started, frame.draw_end),
        "duration_ms": duration_ms(frame.draw_duration()),
        "dirty_at_ms": frame.dirty_at.map(|at| offset_ms(started, at)),
        "signal_at_ms": frame.signal_at.map(|at| offset_ms(started, at)),
        "invalidations": frame.invalidations,
        "refresh_interval_ms": frame.refresh_interval.map(duration_ms),
        "phases_ms": {
            "request_layout": duration_ms(frame.phases.request_layout),
            "prepaint": duration_ms(frame.phases.prepaint),
            "paint": duration_ms(frame.phases.paint),
        },
    })
}

fn present_json(started: Instant, present: PresentTiming) -> Value {
    json!({
        "window_id": present.window_id.as_u64(),
        "start_ms": offset_ms(started, present.present_start),
        "end_ms": offset_ms(started, present.present_end),
        "duration_ms": duration_ms(present.present_duration()),
        "animation_interval_ms": present.animation_interval.map(duration_ms),
    })
}

fn entry_json(started: Instant, entry: ForegroundJournalEntry) -> Value {
    match entry {
        ForegroundJournalEntry::Event(event) => event_json(started, event),
        ForegroundJournalEntry::Boundary(boundary) => match boundary {
            IntervalBoundary::Presented(frame) => json!({
                "kind": "presented_boundary",
                "draw": draw_json(started, frame.frame),
                "present": present_json(started, frame.presentation),
            }),
            IntervalBoundary::FrameSkipped(skipped) => json!({
                "kind": "frame_skipped",
                "window_id": skipped.window_id.as_u64(),
                "at_ms": offset_ms(started, skipped.at),
                "reason": format!("{:?}", skipped.reason),
            }),
            IntervalBoundary::Idle { ended_at } => json!({
                "kind": "idle_boundary", "at_ms": offset_ms(started, ended_at),
            }),
            IntervalBoundary::PowerTransition { ended_at } => json!({
                "kind": "power_transition", "at_ms": offset_ms(started, ended_at),
            }),
        },
        ForegroundJournalEntry::FrameState(state) => match state {
            FrameStateChange::Pending {
                window_id,
                dirty_at,
            } => json!({
                "kind": "frame_pending", "window_id": window_id.as_u64(),
                "at_ms": offset_ms(started, dirty_at),
            }),
            FrameStateChange::Closed { window_id, at } => json!({
                "kind": "window_closed", "window_id": window_id.as_u64(),
                "at_ms": offset_ms(started, at),
            }),
        },
        ForegroundJournalEntry::PlatformSignal(signal) => json!({
            "kind": "platform_signal", "window_id": signal.window_id.as_u64(),
            "signal_at_ms": signal.signal_at.map(|at| offset_ms(started, at)),
            "handled_at_ms": offset_ms(started, signal.handled_at),
            "source": format!("{:?}", signal.source),
        }),
        ForegroundJournalEntry::ReentrantFrameSkipped { window_id, at } => json!({
            "kind": "reentrant_frame_skipped", "window_id": window_id.as_u64(),
            "at_ms": offset_ms(started, at),
        }),
        ForegroundJournalEntry::Discontinuity { lost } => json!({
            "kind": "discontinuity", "lost": lost,
        }),
    }
}

fn event_json(started: Instant, event: ForegroundEvent) -> Value {
    match event {
        ForegroundEvent::TaskPoll(task) => json!({
            "kind": "task_poll",
            "start_ms": offset_ms(started, task.start),
            "end_ms": offset_ms(started, task.end.0),
            "duration_ms": duration_ms(task.poll_duration()),
            "spawned_ms": offset_ms(started, task.spawned.0),
            "location": {
                "file": task.location.file(), "line": task.location.line(),
                "column": task.location.column(),
            },
        }),
        ForegroundEvent::Action(action) => json!({
            "kind": "action", "name": action.name,
            "start_ms": offset_ms(started, action.start),
            "end_ms": offset_ms(started, action.end),
            "duration_ms": duration_ms(action.end.duration_since(action.start)),
        }),
        ForegroundEvent::Input(input) => json!({
            "kind": "input", "input_kind": input.kind,
            "start_ms": offset_ms(started, input.start),
            "end_ms": offset_ms(started, input.end),
            "duration_ms": duration_ms(input.end.duration_since(input.start)),
            "caused_invalidation": input.caused_invalidation,
        }),
        ForegroundEvent::Draw(frame) => json!({
            "kind": "draw", "frame": draw_json(started, frame),
        }),
        ForegroundEvent::View(view) => json!({
            "kind": "view",
            "name": view.name, "phase": view.phase.as_str(),
            "start_ms": offset_ms(started, view.start),
            "end_ms": offset_ms(started, view.end),
            "duration_ms": duration_ms(view.end.duration_since(view.start)),
            "self_duration_ms": duration_ms(view.self_duration),
        }),
        ForegroundEvent::Present(present) => json!({
            "kind": "present", "presentation": present_json(started, present),
        }),
        ForegroundEvent::SmallPolls(polls) => json!({
            "kind": "small_polls",
            "start_ms": offset_ms(started, polls.since),
            "end_ms": offset_ms(started, polls.until),
            "count": polls.summary.count,
            "total_ms": duration_ms(polls.summary.total),
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn task_offsets_preserve_work_started_before_navigation() {
        let started = Instant::now();
        let mut task = profiler::TaskTiming::placeholder();
        task.location = std::panic::Location::caller();
        task.spawned.0 = started - Duration::from_millis(5);
        task.start = started - Duration::from_millis(2);
        task.end.0 = started + Duration::from_millis(3);
        let record = event_json(started, ForegroundEvent::TaskPoll(task));
        assert_eq!(record["spawned_ms"], -5.);
        assert_eq!(record["start_ms"], -2.);
        assert_eq!(record["end_ms"], 3.);
        assert_eq!(record["duration_ms"], 5.);
        assert_eq!(record["location"]["file"], file!());
        assert!(record["location"]["line"].as_u64().unwrap() > 0);
    }

    #[test]
    fn trace_guard_restores_previous_setting_on_unwind() {
        let original = profiler::trace_enabled();
        for previous in [false, true] {
            profiler::set_trace_enabled(previous);
            let _ = std::panic::catch_unwind(|| {
                let _guard = TraceGuard::new();
                assert!(profiler::trace_enabled());
                panic!("injected early exit");
            });
            assert_eq!(profiler::trace_enabled(), previous);
        }
        profiler::set_trace_enabled(original);
    }
}
