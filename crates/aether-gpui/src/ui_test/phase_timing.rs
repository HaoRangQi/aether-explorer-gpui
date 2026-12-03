//! 与导航时钟对齐的根元素耗时。仅在显式诊断时记录，正常构建不包含此模块。
use aether_platform_macos::test_timing::thread_cpu_time;
use gpui_kit::{
    AnyElement, App, Bounds, Element, ElementId, GlobalElementId, InspectorElementId, IntoElement,
    LayoutId, Pixels, Window,
};
use serde_json::{Value, json};
use std::{
    cell::RefCell,
    time::{Duration, Instant},
};

struct Record {
    phase: &'static str,
    start: Instant,
    end: Instant,
    cpu: Option<Duration>,
    cpu_start: Option<Duration>,
    cpu_end: Option<Duration>,
}

thread_local! {
    static RECORDS: RefCell<Option<Vec<Record>>> = const { RefCell::new(None) };
}

pub(super) fn begin() {
    RECORDS.with(|records| *records.borrow_mut() = Some(Vec::new()));
}

pub(super) fn finish(started: Instant) -> Value {
    let records = RECORDS.with(|records| records.borrow_mut().take());
    json!(records.map(|records| {
        records
            .into_iter()
            .map(|r| {
                json!({
                    "phase": r.phase,
                    "start_ms": r.start.saturating_duration_since(started).as_secs_f64() * 1000.,
                    "end_ms": r.end.saturating_duration_since(started).as_secs_f64() * 1000.,
                    "wall_ms": (r.end - r.start).as_secs_f64() * 1000.,
                    "thread_cpu_ms": r.cpu.map(|d| d.as_secs_f64() * 1000.),
                    "cpu_start_ms": r.cpu_start.map(|d| d.as_secs_f64() * 1000.),
                    "cpu_end_ms": r.cpu_end.map(|d| d.as_secs_f64() * 1000.),
                })
            })
            .collect::<Vec<_>>()
    }))
}

pub(crate) struct Phase(Option<(&'static str, Instant, Option<Duration>)>);

impl Phase {
    pub(crate) fn begin(name: &'static str) -> Self {
        let active = RECORDS.with(|r| r.borrow().is_some());
        Self(active.then(|| (name, Instant::now(), thread_cpu_time().ok())))
    }
}

impl Drop for Phase {
    fn drop(&mut self) {
        let Some((phase, start, cpu_start)) = self.0 else {
            return;
        };
        let end = Instant::now();
        let cpu_end = thread_cpu_time().ok();
        let cpu = cpu_start.zip(cpu_end).and_then(|(a, b)| b.checked_sub(a));
        RECORDS.with(|records| {
            if let Some(records) = records.borrow_mut().as_mut() {
                records.push(Record {
                    phase,
                    start,
                    end,
                    cpu,
                    cpu_start,
                    cpu_end,
                });
            }
        });
    }
}

pub(crate) fn probe(element: impl IntoElement) -> AnyElement {
    let element = element.into_any_element();
    if RECORDS.with(|records| records.borrow().is_some()) {
        TimedRoot(element).into_any_element()
    } else {
        element
    }
}

struct TimedRoot(AnyElement);

impl Element for TimedRoot {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }
    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let _phase = Phase::begin("request_layout");
        (self.0.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let _phase = Phase::begin("prepaint");
        self.0.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let _phase = Phase::begin("paint");
        self.0.paint(window, cx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn records_navigation_offsets_and_stops_at_finish() {
        let started = Instant::now();
        begin();
        {
            let _phase = Phase::begin("render");
        }
        let value = finish(started);
        let records = value.as_array().unwrap();
        assert_eq!(records.len(), 1);
        assert_eq!(records[0]["phase"], "render");
        assert!(records[0]["thread_cpu_ms"].as_f64().unwrap() >= 0.);
        assert!(records[0]["end_ms"].as_f64() >= records[0]["start_ms"].as_f64());
        {
            let _phase = Phase::begin("inactive");
        }
        assert!(finish(started).is_null());
    }
}
