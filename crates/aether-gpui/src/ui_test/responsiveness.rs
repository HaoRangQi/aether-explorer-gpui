use aether_core::RequestKey;
use std::{
    path::{Path, PathBuf},
    sync::Mutex,
    time::Instant,
};

#[derive(Default)]
pub(super) struct Sample {
    pub first_batch_ms: Option<f64>,
    pub first_paint_ms: Option<f64>,
    pub scan_finished_ms: Option<f64>,
    pub delivered_ms: Option<f64>,
    pub committed_ms: Option<f64>,
    pub final_paint_ms: Option<f64>,
    pub refreshes: usize,
    pub delivered_entries: usize,
    pub largest_batch: usize,
    pub slice_ms: Vec<f64>,
    pub shared_append_prefixes: Vec<usize>,
    pub reproject_injected_entries: Vec<usize>,
    pub foreground_jobs: Vec<ForegroundJob>,
}

pub(super) struct ForegroundJob {
    pub(super) name: &'static str,
    pub(super) started_ms: f64,
    pub(super) duration_ms: f64,
}

struct Probe {
    started: Instant,
    request: Option<RequestKey>,
    latest: Option<RequestKey>,
    path: PathBuf,
    expected: usize,
    sample: Sample,
}

static PROBE: Mutex<Option<Probe>> = Mutex::new(None);

pub(super) fn begin(started: Instant, expected: usize, path: &Path) {
    *PROBE.lock().unwrap() = Some(Probe {
        started,
        expected,
        request: None,
        latest: None,
        path: path.into(),
        sample: Sample::default(),
    });
}

// 在启动扫描线程前绑定请求，避免小目录先于测量初始化完成。
pub(crate) fn bind(request: RequestKey, path: &Path) {
    if let Some(probe) = PROBE.lock().unwrap().as_mut()
        && probe.path == path
    {
        let first = *probe.request.get_or_insert(request);
        if first.tab_id == request.tab_id
            && first.pane_id == request.pane_id
            && probe.latest.replace(request).is_some()
        {
            probe.sample.refreshes += 1;
        }
    }
}

fn record(request: RequestKey, latest: bool, f: impl FnOnce(&mut Sample, usize, f64)) {
    if let Some(probe) = PROBE.lock().unwrap().as_mut()
        && (if latest { probe.latest } else { probe.request }) == Some(request)
    {
        f(
            &mut probe.sample,
            probe.expected,
            probe.started.elapsed().as_secs_f64() * 1000.,
        );
    }
}

pub(crate) fn scan_finished(request: RequestKey) {
    record(request, false, |s, _, now| s.scan_finished_ms = Some(now));
}

pub(crate) fn foreground_job(name: &'static str, started: Instant) {
    let finished = Instant::now();
    if let Some(probe) = PROBE.lock().unwrap().as_mut()
        && let Some(offset) = started.checked_duration_since(probe.started)
    {
        probe.sample.foreground_jobs.push(ForegroundJob {
            name,
            started_ms: offset.as_secs_f64() * 1000.,
            duration_ms: finished.duration_since(started).as_secs_f64() * 1000.,
        });
    }
}

pub(crate) fn record_directory_event(request: RequestKey, count: usize, finished: bool, ms: f64) {
    record(request, false, |s, _, now| {
        if count > 0 {
            s.first_batch_ms.get_or_insert(now);
            s.largest_batch = s.largest_batch.max(count);
            s.delivered_entries += count;
            s.slice_ms.push(ms);
        }
        if finished {
            s.delivered_ms = Some(now);
        }
    });
}

/// 记录共享快照发生追加时的已加载前缀长度；不代表容器复制的条目数。
pub(crate) fn shared_append(request: RequestKey, count: usize) {
    record(request, false, |s, _, _| {
        s.shared_append_prefixes.push(count)
    });
}

/// Records that the stress runner changed the query while this request was still streaming.
pub(crate) fn reproject_injected(request: RequestKey, entries: usize) {
    record(request, false, |s, _, _| {
        s.reproject_injected_entries.push(entries)
    });
}

pub(crate) fn committed(request: RequestKey, count: usize) {
    record(request, true, |s, expected, now| {
        if s.delivered_ms.is_some() && count == expected {
            s.committed_ms.get_or_insert(now);
        }
    });
}

pub(crate) fn painted(request: RequestKey) {
    record(request, true, |s, _, now| {
        s.first_paint_ms.get_or_insert(now);
        if s.committed_ms.is_some() {
            s.final_paint_ms.get_or_insert(now);
        }
    });
}

pub(super) fn final_paint_ms() -> Option<f64> {
    PROBE.lock().unwrap().as_ref()?.sample.final_paint_ms
}

pub(super) fn first_batch_ms() -> Option<f64> {
    PROBE.lock().unwrap().as_ref()?.sample.first_batch_ms
}

pub(super) fn milestones() -> String {
    let guard = PROBE.lock().unwrap();
    let p = guard.as_ref().unwrap();
    let s = &p.sample;
    format!(
        "request={:?} entries={} scan={:?} terminal={:?} commit={:?} first_paint={:?} final_paint={:?}",
        p.request,
        s.delivered_entries,
        s.scan_finished_ms,
        s.delivered_ms,
        s.committed_ms,
        s.first_paint_ms,
        s.final_paint_ms
    )
}

pub(super) fn finish() -> Sample {
    PROBE.lock().unwrap().take().unwrap().sample
}
