//! 每个 Pane 只保留一个运行中的投影和一份合并需求，读取终态随需求传递。
use super::directory_entries::DirectoryEntries;
use std::sync::Arc;

#[derive(Debug)]
pub(crate) enum ProjectionSource {
    ViewChange,
    StreamEnd,
    Replacement(Arc<DirectoryEntries>),
    Enrichment(Arc<DirectoryEntries>),
}

impl ProjectionSource {
    fn merge(self, newer: Self) -> Self {
        match (self, newer) {
            (_, replacement @ Self::Replacement(_)) | (replacement @ Self::Replacement(_), _) => {
                replacement
            }
            (Self::StreamEnd, _) | (_, Self::StreamEnd) => Self::StreamEnd,
            (_, enrichment @ Self::Enrichment(_)) | (enrichment @ Self::Enrichment(_), _) => {
                enrichment
            }
            _ => Self::ViewChange,
        }
    }
}

#[derive(Debug)]
pub(crate) struct ProjectionRequest {
    id: u64,
    pub source: ProjectionSource,
}

#[derive(Debug)]
pub(crate) enum ProjectionCompletion {
    Finished,
    Next(ProjectionRequest),
    Obsolete,
}

struct PendingProjection {
    source: ProjectionSource,
    query: String,
}

#[derive(Default)]
pub(crate) struct ProjectionQueue {
    next_id: u64,
    in_flight: Option<u64>,
    pending: Option<PendingProjection>,
}

impl ProjectionQueue {
    pub(crate) fn is_idle(&self) -> bool {
        self.in_flight.is_none()
    }

    pub fn request(&mut self, source: ProjectionSource, query: &str) -> Option<ProjectionRequest> {
        if self.in_flight.is_some() {
            self.pending = Some(PendingProjection {
                source: match self.pending.take() {
                    Some(pending) => pending.source.merge(source),
                    None => source,
                },
                query: query.to_owned(),
            });
            return None;
        }
        Some(self.start(source))
    }

    fn start(&mut self, source: ProjectionSource) -> ProjectionRequest {
        self.next_id += 1;
        self.in_flight = Some(self.next_id);
        ProjectionRequest {
            id: self.next_id,
            source,
        }
    }

    pub fn complete(
        &mut self,
        request: ProjectionRequest,
        retry: bool,
        current_query: &str,
    ) -> ProjectionCompletion {
        if self.in_flight != Some(request.id) {
            return ProjectionCompletion::Obsolete;
        }
        self.in_flight = None;
        // 旧查询的普通待办不能提前启动尚未 debounce 的新查询。
        let pending = self.pending.take().filter(|pending| {
            !matches!(pending.source, ProjectionSource::ViewChange)
                || pending.query == current_query
        });
        let source = match pending {
            Some(pending) => request.source.merge(pending.source),
            None if retry => request.source,
            None => return ProjectionCompletion::Finished,
        };
        ProjectionCompletion::Next(self.start(source))
    }

    pub fn reset(&mut self) {
        self.in_flight = None;
        self.pending = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enrichment_keeps_latest_snapshot_without_finishing_a_directory_read() {
        let mut queue = ProjectionQueue::default();
        assert!(queue.is_idle());
        let first = queue.request(ProjectionSource::ViewChange, "").unwrap();
        assert!(!queue.is_idle());
        let snapshot = Arc::new(DirectoryEntries::default());
        assert!(
            queue
                .request(ProjectionSource::Enrichment(snapshot.clone()), "")
                .is_none()
        );
        let latest = next(queue.complete(first, false, ""));
        assert!(
            matches!(&latest.source, ProjectionSource::Enrichment(entries) if Arc::ptr_eq(entries, &snapshot))
        );
        assert!(matches!(
            queue.complete(latest, false, ""),
            ProjectionCompletion::Finished
        ));
        assert!(queue.is_idle());
    }

    #[test]
    fn a_directory_replacement_outranks_size_enrichment() {
        let mut queue = ProjectionQueue::default();
        let first = queue.request(ProjectionSource::ViewChange, "").unwrap();
        let replacement = Arc::new(DirectoryEntries::default());
        queue.request(ProjectionSource::Replacement(replacement.clone()), "");
        queue.request(ProjectionSource::Enrichment(Arc::default()), "");
        let latest = next(queue.complete(first, false, ""));
        assert!(
            matches!(&latest.source, ProjectionSource::Replacement(entries) if Arc::ptr_eq(entries, &replacement))
        );
    }

    #[test]
    fn stale_pending_view_change_waits_for_the_current_queries_debounce() {
        let mut queue = ProjectionQueue::default();
        let first = queue.request(ProjectionSource::ViewChange, "q0").unwrap();
        assert!(queue.request(ProjectionSource::ViewChange, "q1").is_none());

        assert!(
            matches!(
                queue.complete(first, false, "q2"),
                ProjectionCompletion::Finished
            ),
            "an older query's pending demand must not start the current query before its debounce"
        );
        assert!(queue.request(ProjectionSource::ViewChange, "q2").is_some());
    }

    #[test]
    fn explicitly_queued_current_query_replaces_the_previous_pending_query() {
        let mut queue = ProjectionQueue::default();
        let first = queue.request(ProjectionSource::ViewChange, "q0").unwrap();
        assert!(queue.request(ProjectionSource::ViewChange, "q1").is_none());
        assert!(queue.request(ProjectionSource::ViewChange, "q2").is_none());

        let latest = next(queue.complete(first, false, "q2"));
        assert!(matches!(latest.source, ProjectionSource::ViewChange));
        assert!(matches!(
            queue.complete(latest, false, "q2"),
            ProjectionCompletion::Finished
        ));
    }

    #[test]
    fn changed_query_without_pending_demand_waits_for_debounce() {
        let mut queue = ProjectionQueue::default();
        let first = queue.request(ProjectionSource::ViewChange, "q0").unwrap();
        assert!(matches!(
            queue.complete(first, false, "q1"),
            ProjectionCompletion::Finished
        ));
        assert!(queue.request(ProjectionSource::ViewChange, "q1").is_some());
    }

    #[test]
    fn unchanged_query_retries_a_stale_snapshot_without_pending_demand() {
        let mut queue = ProjectionQueue::default();
        let first = queue.request(ProjectionSource::ViewChange, "q0").unwrap();
        let retry = next(queue.complete(first, true, "q0"));
        assert!(matches!(retry.source, ProjectionSource::ViewChange));
        assert!(matches!(
            queue.complete(retry, false, "q0"),
            ProjectionCompletion::Finished
        ));
    }

    #[test]
    fn stale_pending_query_does_not_discard_a_current_query_snapshot_retry() {
        let mut queue = ProjectionQueue::default();
        let first = queue.request(ProjectionSource::ViewChange, "q0").unwrap();
        assert!(queue.request(ProjectionSource::ViewChange, "q1").is_none());

        let retry = next(queue.complete(first, true, "q0"));
        assert!(matches!(retry.source, ProjectionSource::ViewChange));
        assert!(matches!(
            queue.complete(retry, false, "q0"),
            ProjectionCompletion::Finished
        ));
    }

    #[test]
    fn stale_pending_query_does_not_delay_a_current_terminal_result() {
        let mut queue = ProjectionQueue::default();
        let first = queue.request(ProjectionSource::StreamEnd, "q0").unwrap();
        assert!(queue.request(ProjectionSource::ViewChange, "q1").is_none());
        assert!(matches!(
            queue.complete(first, false, "q0"),
            ProjectionCompletion::Finished
        ));
    }

    #[test]
    fn rapid_view_changes_start_only_one_projection() {
        let mut queue = ProjectionQueue::default();
        let first = queue.request(ProjectionSource::ViewChange, "").unwrap();
        for _ in 0..100 {
            assert!(
                queue.request(ProjectionSource::ViewChange, "").is_none(),
                "view changes must merge while a projection is running"
            );
        }
        let latest = next(queue.complete(first, false, ""));
        assert!(matches!(latest.source, ProjectionSource::ViewChange));
        assert!(matches!(
            queue.complete(latest, false, ""),
            ProjectionCompletion::Finished
        ));
        assert!(queue.request(ProjectionSource::ViewChange, "").is_some());
    }

    fn next(completion: ProjectionCompletion) -> ProjectionRequest {
        match completion {
            ProjectionCompletion::Next(request) => request,
            other => panic!("expected one latest projection, got {other:?}"),
        }
    }

    #[test]
    fn pending_stream_end_keeps_completion_responsibility_after_more_view_changes() {
        let mut queue = ProjectionQueue::default();
        let first = queue.request(ProjectionSource::ViewChange, "q0").unwrap();
        queue.request(ProjectionSource::StreamEnd, "q1");
        queue.request(ProjectionSource::ViewChange, "q1");
        let final_request = next(queue.complete(first, false, "q2"));
        assert!(matches!(final_request.source, ProjectionSource::StreamEnd));
        assert!(matches!(
            queue.complete(final_request, false, "q2"),
            ProjectionCompletion::Finished
        ));
    }

    #[test]
    fn running_stream_end_keeps_completion_responsibility_when_the_view_changes() {
        let mut queue = ProjectionQueue::default();
        let first = queue.request(ProjectionSource::StreamEnd, "q0").unwrap();
        queue.request(ProjectionSource::ViewChange, "q1");
        let latest = next(queue.complete(first, true, "q2"));
        assert!(matches!(latest.source, ProjectionSource::StreamEnd));
        assert!(matches!(
            queue.complete(latest, false, "q2"),
            ProjectionCompletion::Finished
        ));
    }

    #[test]
    fn stale_stream_snapshots_retry_one_at_a_time_before_the_terminal_event() {
        let mut queue = ProjectionQueue::default();
        let mut current = queue.request(ProjectionSource::ViewChange, "").unwrap();
        for _ in 0..20 {
            current = next(queue.complete(current, true, ""));
            assert!(matches!(current.source, ProjectionSource::ViewChange));
            for _ in 0..10 {
                assert!(queue.request(ProjectionSource::ViewChange, "").is_none());
            }
        }
        let latest = next(queue.complete(current, true, ""));
        assert!(matches!(latest.source, ProjectionSource::ViewChange));
        assert!(matches!(
            queue.complete(latest, false, ""),
            ProjectionCompletion::Finished
        ));
        assert!(queue.request(ProjectionSource::StreamEnd, "").is_some());
    }

    #[test]
    fn replacement_queued_during_a_view_change_uses_the_latest_directory() {
        let mut queue = ProjectionQueue::default();
        let current = Arc::new(DirectoryEntries::default());
        let first = queue.request(ProjectionSource::ViewChange, "q0").unwrap();
        queue.request(ProjectionSource::Replacement(Arc::default()), "q1");
        queue.request(ProjectionSource::Replacement(current.clone()), "q1");
        queue.request(ProjectionSource::ViewChange, "q1");
        let latest = next(queue.complete(first, false, "q2"));
        let ProjectionSource::Replacement(entries) = &latest.source else {
            panic!("pending directory replacement was lost");
        };
        assert!(Arc::ptr_eq(entries, &current));
        assert!(matches!(
            queue.complete(latest, false, "q2"),
            ProjectionCompletion::Finished
        ));
    }

    #[test]
    fn running_replacement_is_retained_across_multiple_view_changes() {
        let mut queue = ProjectionQueue::default();
        let entries = Arc::new(DirectoryEntries::default());
        let first = queue
            .request(ProjectionSource::Replacement(entries.clone()), "q0")
            .unwrap();
        queue.request(ProjectionSource::ViewChange, "q1");
        queue.request(ProjectionSource::ViewChange, "q1");
        let latest = next(queue.complete(first, true, "q2"));
        let ProjectionSource::Replacement(current) = &latest.source else {
            panic!("running replacement snapshot was lost");
        };
        assert!(Arc::ptr_eq(current, &entries));
        assert!(matches!(
            queue.complete(latest, false, "q2"),
            ProjectionCompletion::Finished
        ));
    }

    #[test]
    fn newer_replacement_wins_over_running_replacement_and_view_changes() {
        let mut queue = ProjectionQueue::default();
        let old = Arc::new(DirectoryEntries::default());
        let current = Arc::new(DirectoryEntries::default());
        let first = queue
            .request(ProjectionSource::Replacement(old), "")
            .unwrap();
        queue.request(ProjectionSource::Replacement(current.clone()), "");
        queue.request(ProjectionSource::ViewChange, "");
        let latest = next(queue.complete(first, false, ""));
        let ProjectionSource::Replacement(entries) = &latest.source else {
            panic!("replacement snapshot was lost");
        };
        assert!(Arc::ptr_eq(entries, &current));
        assert!(matches!(
            queue.complete(latest, false, ""),
            ProjectionCompletion::Finished
        ));
    }

    #[test]
    fn reset_prevents_old_completion_from_releasing_the_new_flight() {
        let mut queue = ProjectionQueue::default();
        let old = queue.request(ProjectionSource::StreamEnd, "").unwrap();
        queue.reset();
        let current = queue.request(ProjectionSource::ViewChange, "").unwrap();
        assert!(matches!(
            queue.complete(old, true, ""),
            ProjectionCompletion::Obsolete
        ));
        assert!(queue.request(ProjectionSource::ViewChange, "").is_none());
        let latest = next(queue.complete(current, false, ""));
        assert!(matches!(latest.source, ProjectionSource::ViewChange));
        assert!(matches!(
            queue.complete(latest, false, ""),
            ProjectionCompletion::Finished
        ));
    }

    #[test]
    fn pane_begin_discards_the_previous_generations_projection_demand() {
        use aether_core::{CollectionId, Location};

        let mut pane = crate::state::Pane::new(1, Location::Collection(CollectionId::Favorites));
        let old_key = pane.begin(7);
        let old = pane
            .projection_queue
            .request(ProjectionSource::StreamEnd, "")
            .unwrap();
        pane.projection_queue
            .request(ProjectionSource::ViewChange, "");
        let current_key = pane.begin(7);
        assert_ne!(old_key, current_key);
        let current = pane
            .projection_queue
            .request(ProjectionSource::ViewChange, "")
            .expect("new generation must not wait for an obsolete projection");
        assert!(matches!(
            pane.projection_queue.complete(old, true, ""),
            ProjectionCompletion::Obsolete
        ));
        assert!(matches!(
            pane.projection_queue.complete(current, false, ""),
            ProjectionCompletion::Finished
        ));
    }

    #[test]
    fn tab_suspension_discards_projection_work_before_window_transfer() {
        use aether_core::{CollectionId, Location};

        let mut tab = crate::state::Tab::new(Location::Collection(CollectionId::Favorites));
        let old_key = tab.panes[0].begin(tab.id);
        let old = tab.panes[0]
            .projection_queue
            .request(ProjectionSource::StreamEnd, "")
            .unwrap();
        tab.panes[0]
            .projection_queue
            .request(ProjectionSource::ViewChange, "");
        crate::state::tab_transfer::suspend(&mut tab);
        assert!(!tab.accepts(old_key));
        let queue = &mut tab.panes[0].projection_queue;
        let current = queue
            .request(ProjectionSource::ViewChange, "")
            .expect("suspended pane must not retain the previous window's projection flight");
        assert!(matches!(
            queue.complete(old, true, ""),
            ProjectionCompletion::Obsolete
        ));
        assert!(matches!(
            queue.complete(current, false, ""),
            ProjectionCompletion::Finished
        ));
    }
}
