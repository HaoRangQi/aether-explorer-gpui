pub(crate) mod backdrop;
pub(crate) mod integration;
pub(crate) mod memory;
pub(crate) mod optics;
pub(crate) mod pipeline;
pub(crate) mod scheduler;
pub(crate) mod surface;

// 内置表面沿用原索引，画布透镜按本帧可见的组件追加。
const HOST_SLOTS: usize = 3;
const MAX_COMPONENTS: usize = 8;
const MAX_SLOTS: usize = HOST_SLOTS + MAX_COMPONENTS;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum GlassSource {
    Native,
    Wallpaper,
}

#[cfg(test)]
mod state_tests {
    use super::*;
    use pipeline::tests::Fixture;
    use std::sync::atomic::Ordering;

    struct Group(usize);
    impl CohortTextures for Group {
        fn len(&self) -> usize {
            self.0
        }
    }
    fn upload(frames: &[surface::BgraFrame]) -> anyhow::Result<Group> {
        Ok(Group(frames.len()))
    }
    fn state() -> GlassState<Group> {
        GlassState::default()
    }
    fn ready(state: &mut GlassState<Group>, request: Request) {
        assert!(state.request(request, false));
        let work = state.dispatch().expect("one worker admitted");
        assert!(state.complete_with(work.run(), upload).is_none());
        assert_eq!(state.phase(), WallpaperPhase::Prepared);
    }

    #[test]
    fn controlled_backend_rejects_old_success_and_failure_and_keeps_only_c() {
        let fixture = Fixture::new();
        for success in [false, true] {
            let mut state = state();
            let a = fixture.request();
            assert!(state.request(a.clone(), false));
            let work = state.dispatch().expect("A starts");
            let a_completion = if success {
                work.run()
            } else {
                work.run_with_decoder(|_, _| Err("injected decoder failure"))
            };
            let mut b = a.clone();
            b.key.settings = 2;
            let mut c = a.clone();
            c.key.settings = 3;
            state.request(b, false);
            state.request(c.clone(), false);
            assert_eq!(state.queue.running, Some(1));
            assert_eq!(state.queue.pending, Some(3));
            let work = state
                .complete_with(a_completion, upload)
                .expect("only C starts after A really returned");
            assert!(state.current.is_none());
            assert!(work.request.matches(&c));
            assert!(state.complete_with(work.run(), upload).is_none());
            assert_eq!(
                state.current.as_ref().unwrap().output.request.key.settings,
                3
            );
            state.close();
            assert_eq!(state.memory_usage().bytes, 0);
        }
    }

    #[test]
    fn thousand_requests_do_not_reserve_until_prepared_and_retired_are_drained() {
        let fixture = Fixture::new();
        let mut state = state();
        let mut request = fixture.request();
        state.request(request.clone(), false);
        let a = state.dispatch().expect("A");
        let baseline = state.memory_usage();
        for settings in 2..=1001 {
            request.key.settings = settings;
            state.request(request.clone(), false);
            assert!(state.dispatch().is_none());
            assert_eq!(state.queue.running, Some(1));
            assert_eq!(state.memory_usage(), baseline);
        }
        let c = state
            .complete_with(a.run(), upload)
            .expect("latest pending admitted once");
        assert_eq!(c.generation, 1001);
        assert!(state.complete_with(c.run(), upload).is_none());
        assert_eq!(state.phase(), WallpaperPhase::Prepared);
        let prepared = state.memory_usage();
        assert!(state.dispatch().is_none());
        assert_eq!(state.memory_usage(), prepared);
        let snapshot = state.snapshot();
        let frame = snapshot.begin(true);
        frame.record(true);
        frame.record(true);
        assert_eq!(
            state.phase(),
            WallpaperPhase::Prepared,
            "Ready does not commit before deferred feedback"
        );
        assert!(state.paint_feedback(frame.feedback()).is_none());
        assert_eq!(state.phase(), WallpaperPhase::Visible);
        for settings in 1002..=2001 {
            request.key.settings = settings;
            state.request(request.clone(), false);
            assert!(state.dispatch().is_none());
        }
        assert!(state.needs_cleanup_frame());
        assert_eq!(state.memory_usage().attempts, prepared.attempts);
        let material = state.snapshot().begin(true);
        let next = state
            .paint_feedback(material.feedback())
            .expect("real Material paint retires the prior cohort");
        assert_eq!(next.generation, 2001);
        assert_eq!(state.queue.running, Some(2001));
        assert!(
            state
                .complete_with(Completion::failed(1001, Failure::ImageFailed), upload)
                .is_none()
        );
        assert_eq!(
            state.queue.running,
            Some(2001),
            "duplicate callback cannot release a newer worker"
        );
        state.close();
        assert!(state.complete_with(next.run(), upload).is_none());
        drop(material);
        drop(frame);
        drop(snapshot);
        assert_eq!(state.memory_usage().bytes, 0);
    }

    #[test]
    fn no_pending_and_mismatched_start_do_not_keep_reservations() {
        let fixture = Fixture::new();
        let mut state = state();
        let baseline = state.memory_usage();
        for _ in 0..10 {
            assert!(state.dispatch().is_none());
        }
        assert_eq!(state.memory_usage(), baseline);
        state.request(fixture.request(), false);
        state.queue.pending = Some(99);
        assert!(state.dispatch().is_none());
        assert_eq!(state.memory_usage().bytes, baseline.bytes);
        assert_eq!(state.queue.running, None);
        state.close();
        assert_eq!(state.memory_usage().bytes, 0);
    }

    #[test]
    fn static_decode_and_budget_failures_wait_for_a_changed_key_or_explicit_retry() {
        let fixture = Fixture::new();
        let request = fixture.request();
        let mut state = state();
        state.request(request.clone(), false);
        let completion = state
            .dispatch()
            .unwrap()
            .run_with_decoder(|_, _| Err("injected decode error"));
        assert!(state.complete_with(completion, upload).is_none());
        assert_eq!(state.phase(), WallpaperPhase::ImageFailed);
        let baseline = state.memory_usage();
        for _ in 0..100 {
            assert!(!state.request(request.clone(), false));
            assert!(state.dispatch().is_none());
        }
        assert_eq!(state.memory_usage(), baseline);
        assert!(state.request(request.clone(), true));
        let retry = state.dispatch().unwrap();
        assert!(state.complete_with(retry.run(), upload).is_none());
        assert_eq!(state.phase(), WallpaperPhase::Prepared);
        state.close();
        assert_eq!(state.memory_usage().bytes, 0);
        let mut limited =
            GlassState::<Group>::with_budget(SNAPSHOT_OVERHEAD + 1, Arc::new(SystemClock));
        limited.request(request.clone(), false);
        assert!(limited.dispatch().is_none());
        assert_eq!(limited.phase(), WallpaperPhase::OverBudget);
        let attempts = limited.memory_usage().attempts;
        for _ in 0..100 {
            limited.request(request.clone(), false);
            assert!(limited.dispatch().is_none());
        }
        assert_eq!(limited.memory_usage().attempts, attempts);
        limited.close();
        assert_eq!(limited.memory_usage().bytes, 0);
    }

    #[test]
    fn final_candidate_exposes_each_foreground_minimum_through_the_paint_snapshot() {
        let fixture = Fixture::new();
        let mut request = fixture.request();
        let slot = request.slots[0].as_mut().unwrap();
        slot.radius = 0.0;
        slot.grade = optics::Grade {
            tint: [1.0; 3],
            alpha: 1.0,
            ..optics::Grade::identity()
        };
        slot.foregrounds = pipeline::Foregrounds::new(&[
            [0.0, 0.0, 0.0, 1.0],
            [0.25, 0.25, 0.25, 1.0],
            [0.4, 0.4, 0.4, 1.0],
        ])
        .unwrap();
        let mut state = state();
        ready(&mut state, request);
        let snapshot = state.snapshot();
        let minima = snapshot
            .min_contrasts(0)
            .expect("the adopted candidate must retain every foreground minimum");
        for (value, foreground) in minima.into_iter().zip([0.0, 0.25, 0.4]) {
            let expected = optics::contrast([foreground; 3], [1.0; 3]);
            assert!((value.unwrap() - expected).abs() < 1e-10);
        }
        assert_eq!(snapshot.min_contrasts(1), None);
        assert_eq!(snapshot.min_contrasts(3), None);
        state.close();
        drop(snapshot);
        assert_eq!(state.memory_usage().bytes, 0);
    }

    #[test]
    fn cold_restore_reduces_only_the_repaint_not_the_request_or_next_change() {
        let fixture = Fixture::new();
        let mut request = fixture.request();
        request.slots = vec![request.slots[0]; 3];
        let mut state = state();
        ready(&mut state, request.clone());
        assert_eq!(state.current.as_ref().unwrap().output.frames[0].width, 64);
        state.set_visible(false);
        assert_eq!(state.memory_usage().bytes, SNAPSHOT_OVERHEAD);
        state.set_visible(true);
        let repaint = state.dispatch().expect("one cold repaint").run();
        let output = repaint.result.as_ref().unwrap();
        assert!(output.request.matches(&request));
        assert_eq!(output.frames[0].width, 32);
        assert_eq!(output.frames.len(), 4);
        assert!(output.frames[1..].iter().all(|frame| frame.width == 15));
        assert!(state.complete_with(repaint, upload).is_none());
        assert!(!state.request(request.clone(), false));
        request.key.settings += 1;
        ready(&mut state, request);
        assert_eq!(state.current.as_ref().unwrap().output.frames[0].width, 64);
        state.close();
        assert_eq!(state.memory_usage().bytes, 0);
    }

    #[test]
    fn static_failure_visibility_restore_waits_for_explicit_retry() {
        let fixture = Fixture::new();
        let request = fixture.request();
        let mut state = state();
        state.request(request.clone(), false);
        let completion = state
            .dispatch()
            .unwrap()
            .run_with_decoder(|_, _| Err("injected static decode failure"));
        state.complete_with(completion, upload);
        let baseline = state.memory_usage();
        state.set_visible(false);
        state.set_visible(true);
        assert_eq!(
            state.phase(),
            WallpaperPhase::ImageFailed,
            "visibility must not turn a static failure into an implicit retry"
        );
        assert!(!state.request(request.clone(), false));
        assert!(state.dispatch().is_none());
        assert_eq!(state.memory_usage(), baseline);
        assert!(state.request(request, true));
        let work = state.dispatch().expect("an explicit retry may restart");
        state.complete_with(work.run(), upload);
        state.close();
        assert_eq!(state.memory_usage().bytes, 0);
    }

    #[test]
    fn static_failure_invalid_float_snapshot_is_deduplicated_by_failed_key() {
        let fixture = Fixture::new();
        let mut request = fixture.request();
        request.slots[0].as_mut().unwrap().radius = f64::NAN;
        let mut state = state();
        state.request(request.clone(), false);
        assert!(state.dispatch().is_none());
        assert_eq!(state.phase(), WallpaperPhase::ImageFailed);
        let baseline = state.memory_usage();
        let generation = state.queue.current;
        for _ in 0..100 {
            assert!(
                !state.request(request.clone(), false),
                "NaN equality cannot bypass the sticky failure key"
            );
            assert!(state.dispatch().is_none());
        }
        assert_eq!(state.queue.current, generation);
        assert_eq!(state.memory_usage(), baseline);
        let mut changed = fixture.request();
        changed.key.geometry += 1;
        assert!(state.request(changed, false));
        let work = state.dispatch().expect("a changed key may recover");
        state.complete_with(work.run(), upload);
        state.close();
        assert_eq!(state.memory_usage().bytes, 0);
    }

    struct ManualClock {
        start: Instant,
        millis: AtomicU64,
    }
    impl ManualClock {
        fn new() -> Self {
            Self {
                start: Instant::now(),
                millis: AtomicU64::new(0),
            }
        }
    }
    impl Clock for ManualClock {
        fn now(&self) -> Instant {
            self.start + std::time::Duration::from_millis(self.millis.load(Ordering::Acquire))
        }
    }

    #[test]
    fn slow_uninterruptible_decode_keeps_running_until_real_return_and_then_runs_c() {
        let fixture = Fixture::new();
        let clock = Arc::new(ManualClock::new());
        let mut state = GlassState::<Group>::with_budget(WINDOW_CPU_LIMIT, clock.clone());
        let mut request = fixture.request();
        state.request(request.clone(), false);
        let a = state.dispatch().unwrap();
        let baseline = state.memory_usage();
        let completion = a.run_with_decoder(|source, check| {
            clock.millis.store(251, Ordering::Release);
            state.poll_deadline();
            assert_eq!(state.phase(), WallpaperPhase::ImageFailed);
            assert_eq!(check.poll(), Err(Failure::Deadline));
            request.key.settings = 3;
            state.request(request.clone(), false);
            assert!(
                state.dispatch().is_none(),
                "soft timeout cannot free the still executing decoder"
            );
            assert_eq!(state.queue.running, Some(1));
            assert_eq!(state.memory_usage(), baseline);
            source.decode_with_check(&mut || Ok(()))
        });
        assert!(matches!(completion.result, Err(Failure::Cancelled)));
        let c = state.complete_with(completion, upload).unwrap();
        assert_eq!(c.generation, 2);
        assert!(state.complete_with(c.run(), upload).is_none());
        state.close();
        assert_eq!(state.memory_usage().bytes, 0);
    }

    #[test]
    fn changed_theme_full_key_close_and_two_window_generations_are_isolated() {
        let fixture = Fixture::new();
        let request = fixture.request();
        let mut a = state();
        let mut b = state();
        a.request(request.clone(), false);
        b.request(request.clone(), false);
        let wa = a.dispatch().unwrap();
        let wb = b.dispatch().unwrap();
        let old_theme = wa.run();
        let mut changed = request.clone();
        changed.key.theme += 1;
        a.request(changed, false);
        assert_eq!(
            wb.check.poll(),
            Ok(()),
            "another window cannot cancel this worker"
        );
        let next = a.complete_with(old_theme, upload).unwrap();
        assert!(a.current.is_none());
        a.close();
        assert!(a.complete_with(next.run(), upload).is_none());
        assert_eq!(a.memory_usage().bytes, 0);
        assert!(b.complete_with(wb.run(), upload).is_none());
        assert_eq!(b.phase(), WallpaperPhase::Prepared);
        b.close();
        assert_eq!(b.memory_usage().bytes, 0);
    }

    #[test]
    fn full_snapshot_mutation_and_upload_failure_cannot_commit_or_loop() {
        let fixture = Fixture::new();
        let request = fixture.request();
        for mutation in 0..6 {
            let mut state = state();
            state.request(request.clone(), false);
            let mut completion = state.dispatch().unwrap().run();
            let output = completion.result.as_mut().unwrap();
            match mutation {
                0 => output.request.key.wallpaper += 1,
                1 => output.request.key.theme += 1,
                2 => output.request.key.geometry += 1,
                3 => output.request.key.source = GlassSource::Native,
                4 => output.request.slots[0].as_mut().unwrap().bounds.origin.x += 0.1,
                _ => output.generation += 1,
            }
            let mut uploads = 0;
            assert!(
                state
                    .complete_with(completion, |frames| {
                        uploads += 1;
                        upload(frames)
                    })
                    .is_none()
            );
            assert_eq!(uploads, 0);
            assert!(state.current.is_none());
            state.close();
            assert_eq!(state.memory_usage().bytes, 0);
        }
        let mut state = state();
        state.request(request.clone(), false);
        let completion = state.dispatch().unwrap().run();
        assert!(
            state
                .complete_with(completion, |_| anyhow::bail!("injected create failure"))
                .is_none()
        );
        assert_eq!(state.phase(), WallpaperPhase::ImageFailed);
        assert!(!state.request(request.clone(), false));
        assert!(state.request(request, true));
        let work = state.dispatch().unwrap();
        assert!(state.complete_with(work.run(), upload).is_none());
        state.close();
        assert_eq!(state.memory_usage().bytes, 0);
    }

    #[test]
    fn unseen_prepared_releases_directly_and_off_hidden_close_remove_scene_owners() {
        let fixture = Fixture::new();
        let mut request = fixture.request();
        let mut state = state();
        ready(&mut state, request.clone());
        request.key.settings += 1;
        state.request(request.clone(), false);
        assert!(
            state.retired.is_none(),
            "unattempted Prepared never entered scene"
        );
        let next = state.dispatch().unwrap();
        assert!(state.complete_with(next.run(), upload).is_none());
        let snapshot = state.snapshot();
        let frame = snapshot.begin(true);
        frame.record(true);
        frame.record(true);
        state.paint_feedback(frame.feedback());
        state.deactivate();
        assert!(state.current.is_none());
        assert!(state.needs_cleanup_frame());
        assert_eq!(
            frame.status(),
            PaintStatus::Failed,
            "an old lease must be invalid immediately after off"
        );
        let clear = state.snapshot().begin(true);
        assert!(state.paint_feedback(clear.feedback()).is_none());
        assert!(!state.needs_cleanup_frame());
        assert!(state.dispatch().is_none());
        drop(clear);
        drop(frame);
        drop(snapshot);
        state.request(request.clone(), true);
        let work = state.dispatch().unwrap();
        state.complete_with(work.run(), upload);
        let held = state.snapshot();
        let painted = held.begin(true);
        state.set_visible(false);
        assert!(state.current.is_none());
        assert!(state.retired.is_none());
        assert_eq!(held.begin(true).status(), PaintStatus::Failed);
        assert!(state.dispatch().is_none());
        state.set_visible(true);
        let work = state.dispatch().expect("restore validates and restarts");
        state.close();
        assert!(state.complete_with(work.run(), upload).is_none());
        drop(painted);
        drop(held);
        assert_eq!(state.memory_usage().bytes, 0);
    }

    #[test]
    fn three_real_2048_sources_keep_stage_reservations_bounded_and_finish_at_zero() {
        let fixtures = [
            Fixture::sized(2048, 2048, 1),
            Fixture::sized(2048, 2048, 2),
            Fixture::sized(2048, 2048, 3),
        ];
        let clock = Arc::new(ManualClock::new());
        let mut state = GlassState::<Group>::with_budget(WINDOW_CPU_LIMIT, clock);
        let mut stable = 0;
        for (index, fixture) in fixtures.iter().enumerate() {
            let mut request = fixture.request();
            request.slots = vec![None; 3];
            request.backdrop.width = 8.0;
            request.backdrop.height = 8.0;
            assert_eq!(
                request.source.decode_allocation().unwrap().peak_bytes,
                50 * 1024 * 1024 + 8192
            );
            state.request(request, false);
            let work = state.dispatch().unwrap();
            assert_eq!(state.queue.running, Some(index as u64 + 1));
            assert!(state.dispatch().is_none());
            let completion = work.run();
            assert!(completion.result.is_ok());
            assert!(state.complete_with(completion, upload).is_none());
            assert!(state.memory_usage().peak <= WINDOW_CPU_LIMIT);
            if index == 0 {
                stable = state.memory_usage().bytes;
            } else {
                assert_eq!(
                    state.memory_usage().bytes,
                    stable,
                    "only current decoded source survives"
                );
            }
        }
        assert!(state.memory_usage().peak >= 66 * 1024 * 1024);
        state.close();
        assert_eq!(
            (
                state.memory_usage().bytes,
                state.memory_usage().reservations
            ),
            (0, 0)
        );
    }

    #[test]
    fn stale_success_drops_resident_tickets_before_dispatching_the_latest_at_exact_budget() {
        let fixture = Fixture::new();
        let request = fixture.request();
        let plan = RasterPlan::estimate(&request, &CpuCache::default(), false).unwrap();
        let mut state = GlassState::<Group>::with_budget(
            SNAPSHOT_OVERHEAD + plan.peak_bytes,
            Arc::new(SystemClock),
        );
        state.request(request.clone(), false);
        let a = state.dispatch().unwrap().run();
        let mut c = request;
        c.key.settings += 1;
        state.request(c, false);
        let latest = state
            .complete_with(a, upload)
            .expect("stale output must release before the next reservation");
        assert_eq!(latest.generation, 2);
        state.close();
        state.complete_with(latest.run(), upload);
        assert_eq!(state.memory_usage().bytes, 0);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum GlassBackend {
    Solid,
    Native,
    WallpaperLens,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum GlassReason {
    Disabled,
    ReduceTransparency,
    IncreaseContrast,
    NativeUnsupported,
    NativeFailed,
    MissingWallpaper,
    Loading,
    ImageFailed,
    OverBudget,
    Readability,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct GlassSystemPolicy {
    pub reduce_transparency: bool,
    pub increase_contrast: bool,
    pub reduce_motion: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum WallpaperPhase {
    Loading,
    Prepared,
    Visible,
    ImageFailed,
    OverBudget,
    Readability,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct GlassInputs {
    pub enabled: bool,
    pub source: GlassSource,
    pub policy: GlassSystemPolicy,
    pub native_supported: bool,
    pub native_applied: bool,
    pub wallpaper_present: bool,
    pub wallpaper_phase: WallpaperPhase,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct GlassDecision {
    pub requested: GlassBackend,
    pub effective: GlassBackend,
    pub reason: Option<GlassReason>,
}

pub(crate) fn resolve_glass(input: GlassInputs) -> GlassDecision {
    let requested = match (input.enabled, input.source) {
        (false, _) => GlassBackend::Solid,
        (true, GlassSource::Native) => GlassBackend::Native,
        (true, GlassSource::Wallpaper) => GlassBackend::WallpaperLens,
    };
    let reason = if !input.enabled {
        Some(GlassReason::Disabled)
    } else if input.policy.reduce_transparency {
        Some(GlassReason::ReduceTransparency)
    } else if input.policy.increase_contrast {
        Some(GlassReason::IncreaseContrast)
    } else {
        match input.source {
            GlassSource::Native if !input.native_supported => Some(GlassReason::NativeUnsupported),
            GlassSource::Native if !input.native_applied => Some(GlassReason::NativeFailed),
            GlassSource::Native => None,
            GlassSource::Wallpaper if !input.wallpaper_present => {
                Some(GlassReason::MissingWallpaper)
            }
            GlassSource::Wallpaper => match input.wallpaper_phase {
                WallpaperPhase::Loading | WallpaperPhase::Prepared => Some(GlassReason::Loading),
                WallpaperPhase::Visible => None,
                WallpaperPhase::ImageFailed => Some(GlassReason::ImageFailed),
                WallpaperPhase::OverBudget => Some(GlassReason::OverBudget),
                WallpaperPhase::Readability => Some(GlassReason::Readability),
            },
        }
    };
    GlassDecision {
        requested,
        effective: if reason.is_some() {
            GlassBackend::Solid
        } else {
            requested
        },
        reason,
    }
}

#[cfg(any(test, all(feature = "visual-test", target_os = "macos")))]
use memory::MemoryUsage;
use memory::{MemoryLedger, Reservation, WINDOW_CPU_LIMIT};
use pipeline::{
    Clock, Completion, CpuCache, Failure, RasterPlan, Request, SNAPSHOT_OVERHEAD, SystemClock, Work,
};
use scheduler::LatestOnly;
use std::{
    rc::Rc,
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
    time::Instant,
};
use surface::{
    Cohort, CohortTextures, OwnerLedger, PaintFeedback, PaintSnapshot, PaintStatus, TextureGroup,
};

struct PendingRequest {
    id: u64,
    request: Request,
    cold_restore: bool,
}

/// 每窗唯一协调入口；后台只取得 Work，scene 只取得 O(1) PaintSnapshot。
pub(crate) struct GlassState<G: CohortTextures = TextureGroup> {
    queue: LatestOnly,
    cancellation: Arc<AtomicU64>,
    visible: bool,
    needs_wallpaper: bool,
    latest: Option<Request>,
    pending: Option<PendingRequest>,
    cache: CpuCache,
    current: Option<Rc<Cohort<G>>>,
    retired: Option<Rc<Cohort<G>>>,
    failed: Option<Request>,
    phase: WallpaperPhase,
    ledger: MemoryLedger,
    overhead: Option<Arc<Reservation>>,
    textures: OwnerLedger,
    clock: Arc<dyn Clock>,
    deadline: Option<Instant>,
}
impl<G: CohortTextures> Default for GlassState<G> {
    fn default() -> Self {
        Self::with_budget(WINDOW_CPU_LIMIT, Arc::new(SystemClock))
    }
}
impl<G: CohortTextures> GlassState<G> {
    fn with_budget(limit: usize, clock: Arc<dyn Clock>) -> Self {
        let ledger = MemoryLedger::new(limit);
        let overhead = ledger.try_reserve(SNAPSHOT_OVERHEAD).map(Arc::new);
        Self {
            queue: LatestOnly::default(),
            cancellation: Arc::new(AtomicU64::new(0)),
            visible: true,
            needs_wallpaper: false,
            latest: None,
            pending: None,
            cache: CpuCache::default(),
            current: None,
            retired: None,
            failed: None,
            phase: WallpaperPhase::Loading,
            ledger,
            overhead,
            textures: OwnerLedger::default(),
            clock,
            deadline: None,
        }
    }
    fn advance(&mut self) -> Option<u64> {
        let id = self.queue.current.checked_add(1)?;
        self.cancellation.store(id, Ordering::Release);
        Some(id)
    }
    fn retire_current(&mut self, immediate: bool) {
        let Some(current) = self.current.take() else {
            return;
        };
        if immediate || !current.attempted() {
            current.remove();
        } else {
            debug_assert!(self.retired.is_none(), "only one retired cohort may exist");
            self.retired = Some(current);
        }
    }
    fn fail(&mut self, failure: Failure) {
        self.phase = match failure {
            Failure::OverBudget => WallpaperPhase::OverBudget,
            Failure::Readability => WallpaperPhase::Readability,
            _ => WallpaperPhase::ImageFailed,
        };
        self.failed = self.latest.clone();
        self.pending = None;
        self.queue.pending = None;
    }
    /// 每次只替换普通 pending；从不 reserve 或自动启动 worker。
    pub fn request(&mut self, request: Request, retry: bool) -> bool {
        if self.queue.closed {
            return false;
        }
        if !retry
            && (self
                .failed
                .as_ref()
                .is_some_and(|failed| failed.key == request.key)
                || self
                    .latest
                    .as_ref()
                    .is_some_and(|old| old.matches(&request)))
        {
            return false;
        }
        let Some(id) = self.advance() else {
            self.close();
            return false;
        };
        self.retire_current(false);
        self.needs_wallpaper = true;
        self.latest = Some(request.clone());
        self.failed = None;
        self.phase = WallpaperPhase::Loading;
        self.pending = Some(PendingRequest {
            id,
            request,
            cold_restore: false,
        });
        self.queue.request_with_permit(id, false);
        true
    }
    /// 先检查无副作用门槛，再最多两次估算/预留；唯一可产生真实 Work 的入口。
    pub fn dispatch(&mut self) -> Option<Work> {
        if self.queue.running.is_some()
            || self.pending.is_none()
            || self.queue.pending.is_none()
            || !self.visible
            || self.queue.closed
            || !self.needs_wallpaper
            || self.current.is_some()
            || self.retired.is_some()
        {
            return None;
        }
        let overhead = self.overhead.clone()?;
        let pending = self.pending.as_ref()?;
        let mut admission = None;
        // 恢复时 CPU 缓存和纹理已清空；只对本次冷绘使用现有的低采样档。
        let attempts: &[bool] = if pending.cold_restore {
            &[true]
        } else {
            &[false, true]
        };
        for &reduced in attempts {
            match RasterPlan::estimate(&pending.request, &self.cache, reduced) {
                Ok(plan) => {
                    if let Some(ticket) = self.ledger.try_reserve(plan.peak_bytes) {
                        admission = Some((plan, ticket));
                        break;
                    }
                }
                Err(Failure::OverBudget) => {}
                Err(failure) => {
                    self.fail(failure);
                    return None;
                }
            }
        }
        let Some((plan, ticket)) = admission else {
            self.fail(Failure::OverBudget);
            return None;
        };
        let id = pending.id;
        if self.queue.start_pending(true) != Some(id) {
            self.queue.running = None;
            self.queue.pending = Some(id);
            drop(ticket);
            return None;
        }
        let request = self.pending.take()?.request;
        let work = Work::admitted(
            request,
            plan,
            self.cache.clone(),
            ticket,
            pipeline::WorkCheck::new(id, self.cancellation.clone(), self.clock.clone()),
            overhead,
        );
        self.deadline = Some(work.check.deadline);
        Some(work)
    }
    /// 所有真实回调先释放 LatestOnly 的 running，再校验完整键、上传整组和统一准入。
    pub fn complete_with(
        &mut self,
        completion: Completion,
        upload: impl FnOnce(&[surface::BgraFrame]) -> anyhow::Result<G>,
    ) -> Option<Work> {
        let id = completion.generation;
        if self.queue.running != Some(id) {
            return None;
        }
        let (current, next) = self.queue.complete_with_permit(id, false);
        debug_assert!(next.is_none());
        self.deadline = None;
        let valid = current
            && self.visible
            && self.needs_wallpaper
            && self.cancellation.load(Ordering::Acquire) == id;
        let result = completion.result;
        if valid {
            match result {
                Ok(output)
                    if output.generation == id
                        && self
                            .latest
                            .as_ref()
                            .is_some_and(|r| r.matches(&output.request)) =>
                {
                    match upload(&output.frames) {
                        Ok(group) if group.len() == output.frames.len() => {
                            self.cache = output.cache.clone();
                            self.current = Some(Rc::new(Cohort::new(output, group)));
                            self.phase = WallpaperPhase::Prepared;
                        }
                        _ => self.fail(Failure::ImageFailed),
                    }
                }
                Ok(_) => self.fail(Failure::ImageFailed),
                Err(failure) => {
                    self.cache = CpuCache::default();
                    self.fail(failure);
                }
            }
        } else {
            drop(result);
        }
        self.dispatch()
    }
    /// 只在真实 finalizer 的 deferred 回调中调用；paint 内不借 Explorer、不释放 cohort。
    pub fn paint_feedback(&mut self, feedback: PaintFeedback) -> Option<Work> {
        if self.queue.closed
            || feedback.epoch != self.queue.current
            || self.cancellation.load(Ordering::Acquire) != feedback.epoch
        {
            return None;
        }
        if let Some(retired) = &self.retired
            && feedback.retired == Some(retired.output.generation)
            && feedback.painted != Some(retired.output.generation)
        {
            retired.remove();
            self.retired = None;
        }
        if feedback.painted == self.current.as_ref().map(|c| c.output.generation)
            && self.current.is_some()
        {
            match feedback.status {
                PaintStatus::Ready => self.phase = WallpaperPhase::Visible,
                PaintStatus::Failed => {
                    self.fail(Failure::ImageFailed);
                    self.retire_current(false);
                }
                PaintStatus::Pending => {}
            }
        }
        self.dispatch()
    }
    pub fn snapshot(&self) -> PaintSnapshot<G> {
        PaintSnapshot::new(
            self.queue.current,
            self.cancellation.clone(),
            self.current.clone(),
            self.retired.as_ref().map(|c| c.output.generation),
        )
    }
    pub fn phase(&self) -> WallpaperPhase {
        self.phase
    }
    #[cfg(any(test, all(feature = "visual-test", target_os = "macos")))]
    pub fn memory_usage(&self) -> MemoryUsage {
        self.ledger.usage()
    }
    #[cfg(all(feature = "visual-test", target_os = "macos"))]
    pub(crate) fn resource_watch(&self) -> (MemoryLedger, OwnerLedger) {
        (self.ledger.clone(), self.textures.clone())
    }
    #[cfg(test)]
    pub fn poll_deadline(&mut self) {
        if self.queue.running.is_some() && self.deadline.is_some_and(|d| self.clock.now() >= d) {
            self.phase = WallpaperPhase::ImageFailed;
        }
    }
    pub fn deactivate(&mut self) {
        if self.queue.closed {
            return;
        }
        if let Some(id) = self.advance() {
            self.queue.invalidate(id);
        }
        self.pending = None;
        self.latest = None;
        self.failed = None;
        self.needs_wallpaper = false;
        self.retire_current(!self.visible);
        self.cache = CpuCache::default();
        self.phase = WallpaperPhase::Loading;
    }
    pub fn set_visible(&mut self, visible: bool) {
        if self.queue.closed || self.visible == visible {
            return;
        }
        self.visible = visible;
        if !visible {
            let request = self.latest.clone();
            if let Some(id) = self.advance() {
                self.queue.invalidate(id);
            }
            self.pending = None;
            self.retire_current(true);
            if let Some(retired) = self.retired.take() {
                retired.remove();
            }
            self.cache = CpuCache::default();
            self.latest = request;
            if self.failed.is_none() {
                self.phase = WallpaperPhase::Loading;
            }
        } else if self.needs_wallpaper
            && self.failed.is_none()
            && let Some(request) = self.latest.clone()
            && self.request(request, true)
            && let Some(pending) = &mut self.pending
        {
            pending.cold_restore = true;
        }
    }
    pub fn close(&mut self) {
        if self.queue.closed {
            return;
        }
        if let Some(id) = self.advance() {
            self.queue.invalidate(id);
        }
        self.queue.close();
        self.pending = None;
        self.latest = None;
        self.failed = None;
        self.needs_wallpaper = false;
        self.retire_current(true);
        if let Some(retired) = self.retired.take() {
            retired.remove();
        }
        self.cache = CpuCache::default();
        self.overhead = None;
        self.phase = WallpaperPhase::Loading;
    }
    pub fn needs_cleanup_frame(&self) -> bool {
        self.visible && self.retired.is_some()
    }
}
impl<G: CohortTextures> Drop for GlassState<G> {
    fn drop(&mut self) {
        self.close();
    }
}
impl GlassState<TextureGroup> {
    pub fn complete(
        &mut self,
        completion: Completion,
        window: &mut gpui_kit::Window,
    ) -> Option<Work> {
        let ledger = self.textures.clone();
        self.complete_with(completion, |frames| {
            TextureGroup::create(window, frames, ledger)
        })
    }
    #[cfg(all(feature = "visual-test", target_os = "macos"))]
    pub fn texture_residency(&self) -> surface::Residency {
        self.textures.get()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn enabled(source: GlassSource) -> GlassInputs {
        GlassInputs {
            enabled: true,
            source,
            policy: GlassSystemPolicy::default(),
            native_supported: true,
            native_applied: true,
            wallpaper_present: true,
            wallpaper_phase: WallpaperPhase::Visible,
        }
    }

    fn fallback(requested: GlassBackend, reason: GlassReason) -> GlassDecision {
        GlassDecision {
            requested,
            effective: GlassBackend::Solid,
            reason: Some(reason),
        }
    }

    #[test]
    fn decision_priority_table_preserves_the_requested_source() {
        let native = enabled(GlassSource::Native);
        let wallpaper = enabled(GlassSource::Wallpaper);
        let both_preferences = GlassSystemPolicy {
            reduce_transparency: true,
            increase_contrast: true,
            reduce_motion: false,
        };
        for (name, input, expected) in [
            (
                "disabled precedes system preferences",
                GlassInputs {
                    enabled: false,
                    policy: both_preferences,
                    ..wallpaper
                },
                fallback(GlassBackend::Solid, GlassReason::Disabled),
            ),
            (
                "reduce transparency precedes contrast",
                GlassInputs {
                    policy: both_preferences,
                    ..native
                },
                fallback(GlassBackend::Native, GlassReason::ReduceTransparency),
            ),
            (
                "reduce transparency keeps wallpaper requested",
                GlassInputs {
                    policy: both_preferences,
                    ..wallpaper
                },
                fallback(GlassBackend::WallpaperLens, GlassReason::ReduceTransparency),
            ),
            (
                "contrast precedes missing wallpaper",
                GlassInputs {
                    policy: GlassSystemPolicy {
                        increase_contrast: true,
                        ..GlassSystemPolicy::default()
                    },
                    wallpaper_present: false,
                    ..wallpaper
                },
                fallback(GlassBackend::WallpaperLens, GlassReason::IncreaseContrast),
            ),
            (
                "unsupported native never selects wallpaper",
                GlassInputs {
                    native_supported: false,
                    ..native
                },
                fallback(GlassBackend::Native, GlassReason::NativeUnsupported),
            ),
            (
                "failed native never selects wallpaper",
                GlassInputs {
                    native_applied: false,
                    ..native
                },
                fallback(GlassBackend::Native, GlassReason::NativeFailed),
            ),
            (
                "native ignores wallpaper failures",
                GlassInputs {
                    wallpaper_present: false,
                    wallpaper_phase: WallpaperPhase::ImageFailed,
                    ..native
                },
                GlassDecision {
                    requested: GlassBackend::Native,
                    effective: GlassBackend::Native,
                    reason: None,
                },
            ),
            (
                "missing wallpaper precedes image failure and native availability",
                GlassInputs {
                    wallpaper_present: false,
                    wallpaper_phase: WallpaperPhase::ImageFailed,
                    ..wallpaper
                },
                fallback(GlassBackend::WallpaperLens, GlassReason::MissingWallpaper),
            ),
            (
                "visible wallpaper is the sole effective backend",
                wallpaper,
                GlassDecision {
                    requested: GlassBackend::WallpaperLens,
                    effective: GlassBackend::WallpaperLens,
                    reason: None,
                },
            ),
        ] {
            assert_eq!(resolve_glass(input), expected, "{name}");
        }
    }

    #[test]
    fn wallpaper_only_becomes_effective_after_visible_paint_feedback() {
        for (phase, reason) in [
            (WallpaperPhase::Loading, GlassReason::Loading),
            (WallpaperPhase::Prepared, GlassReason::Loading),
            (WallpaperPhase::ImageFailed, GlassReason::ImageFailed),
            (WallpaperPhase::OverBudget, GlassReason::OverBudget),
            (WallpaperPhase::Readability, GlassReason::Readability),
        ] {
            assert_eq!(
                resolve_glass(GlassInputs {
                    wallpaper_phase: phase,
                    ..enabled(GlassSource::Wallpaper)
                }),
                fallback(GlassBackend::WallpaperLens, reason),
                "{phase:?}"
            );
        }
    }

    #[test]
    fn reduce_motion_does_not_change_the_material_decision() {
        for source in [GlassSource::Native, GlassSource::Wallpaper] {
            for native_supported in [false, true] {
                for native_applied in [false, true] {
                    for phase in [WallpaperPhase::Loading, WallpaperPhase::Visible] {
                        let input = GlassInputs {
                            native_supported,
                            native_applied,
                            wallpaper_phase: phase,
                            ..enabled(source)
                        };
                        assert_eq!(
                            resolve_glass(GlassInputs {
                                policy: GlassSystemPolicy {
                                    reduce_motion: true,
                                    ..input.policy
                                },
                                ..input
                            }),
                            resolve_glass(input)
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn decisions_never_fall_back_to_the_other_glass_source() {
        for source in [GlassSource::Native, GlassSource::Wallpaper] {
            for (native_supported, native_applied, wallpaper_present) in [
                (false, false, false),
                (false, false, true),
                (false, true, false),
                (false, true, true),
                (true, false, false),
                (true, false, true),
                (true, true, false),
                (true, true, true),
            ] {
                for wallpaper_phase in [
                    WallpaperPhase::Loading,
                    WallpaperPhase::Prepared,
                    WallpaperPhase::Visible,
                    WallpaperPhase::ImageFailed,
                    WallpaperPhase::OverBudget,
                    WallpaperPhase::Readability,
                ] {
                    let input = GlassInputs {
                        native_supported,
                        native_applied,
                        wallpaper_present,
                        wallpaper_phase,
                        ..enabled(source)
                    };
                    let decision = resolve_glass(input);
                    let requested = match source {
                        GlassSource::Native => GlassBackend::Native,
                        GlassSource::Wallpaper => GlassBackend::WallpaperLens,
                    };
                    assert_eq!(decision.requested, requested, "{input:?}");
                    assert!(
                        decision.effective == GlassBackend::Solid
                            || decision.effective == requested,
                        "{input:?}: {decision:?}"
                    );
                    assert_eq!(
                        decision.reason.is_none(),
                        decision.effective != GlassBackend::Solid,
                        "{input:?}: {decision:?}"
                    );
                }
            }
        }
    }
}
