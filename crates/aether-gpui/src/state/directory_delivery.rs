use super::{LoadState, Pane};
use aether_core::{AppError, AppErrorKind, DirectoryEvent, Location};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ReadKind {
    Stream,
    Snapshot,
}

impl Pane {
    /// 读取目录本身失败时，刷新前的条目不是本次读取的部分结果。
    /// 返回是否丢弃了该位置的快照，供当前窗格同步释放预览。
    pub(crate) fn fail_directory_read(&mut self, error: &AppError, kind: ReadKind) -> bool {
        self.stop_watching();
        self.visit_pending = None;
        self.access_denied = error.kind == AppErrorKind::PermissionDenied;
        let at_directory = matches!(self.location, Location::Local(_))
            && error.location.as_ref() == Some(&self.location);
        let missing = at_directory && error.kind == AppErrorKind::NotFound;
        // 流式读取先清空旧数据，后续失败时仍可保留本轮已交付的批次；目录消失除外。
        let unavailable = missing
            || matches!(self.location, Location::Remote { .. })
            || (at_directory
                && !self.access_denied
                && (kind == ReadKind::Snapshot || self.entries.is_empty()));
        if unavailable {
            self.projection_queue.reset();
            self.estimates = None;
            self.tree = Default::default();
            self.selection.clear();
            self.entries = Default::default();
            self.set_projection(Default::default());
            self.projection_metadata = Default::default();
            self.pending_anchor = None;
            self.result_reveal = None;
        }
        let message = if missing {
            format!(
                "{}\n{}",
                crate::i18n::text(
                    "请检查文件夹路径或重新连接磁盘。",
                    "Check the folder path or reconnect the disk.",
                ),
                self.location.display()
            )
        } else {
            crate::i18n::app_error(error)
        };
        self.set_listing_error(message);
        unavailable
    }

    pub(crate) fn set_listing_error(&mut self, message: String) {
        self.loading = if self.entries.is_empty() {
            LoadState::Failed(message)
        } else {
            LoadState::Partial(message)
        };
    }
}

/// 单次 UI 更新接收的最大条目数。
pub const UI_SLICE_LIMIT: usize = 64;

/// 按枚举顺序拆开条目批次，保留 `Finished`、`Failed` 的内容和交付顺序。
pub fn split_event(event: DirectoryEvent) -> Vec<DirectoryEvent> {
    match event {
        DirectoryEvent::Batch { request, entries } => {
            let mut slices = Vec::with_capacity(entries.len().div_ceil(UI_SLICE_LIMIT));
            let mut entries = entries.into_iter();
            loop {
                let slice = entries.by_ref().take(UI_SLICE_LIMIT).collect::<Vec<_>>();
                if slice.is_empty() {
                    break;
                }
                slices.push(DirectoryEvent::Batch {
                    request,
                    entries: slice,
                });
            }
            slices
        }
        terminal => vec![terminal],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::directory_projection::ProjectionSource;
    use aether_core::FileEntry;

    #[test]
    fn losing_the_directory_discards_targets_and_pending_projection_but_not_the_location() {
        let root = tempfile::tempdir().unwrap();
        let entry = FileEntry::from_path(root.path()).unwrap();
        let mut pane = Pane::new(1, Location::Local(root.path().into()));
        pane.begin(1);
        pane.watching = true;
        let subscription = pane.watcher_cancel.clone();
        pane.projected.keys.push(entry.key.clone());
        pane.selection.all(&pane.projected.keys);
        pane.entries = std::sync::Arc::new(vec![entry].into());
        pane.projection_queue
            .request(ProjectionSource::ViewChange, "");
        let error = AppError::new(AppErrorKind::NotFound, "gone").at(root.path());
        assert!(pane.fail_directory_read(&error, ReadKind::Snapshot));
        assert_eq!(pane.location, Location::Local(root.path().into()));
        assert!(
            matches!(&pane.loading, LoadState::Failed(message) if message.ends_with(&root.path().display().to_string()))
        );
        assert!(pane.selection.targets().is_empty() && pane.selection.focused.is_none());
        assert!(pane.entries.is_empty() && pane.projected.keys.is_empty());
        assert!(pane.projection_queue.is_idle() && subscription.is_cancelled());
    }

    #[test]
    fn late_stream_error_preserves_items_delivered_by_this_read() {
        let root = tempfile::tempdir().unwrap();
        let entry = FileEntry::from_path(root.path()).unwrap();
        let mut pane = Pane::new(1, Location::Local(root.path().into()));
        pane.begin(1);
        pane.entries = std::sync::Arc::new(vec![entry].into());
        let error = AppError::internal("late failure").at(root.path());
        assert!(!pane.fail_directory_read(&error, ReadKind::Stream));
        assert!(matches!(pane.loading, LoadState::Partial(_)));
        assert_eq!(pane.entries.len(), 1);
        assert!(pane.fail_directory_read(&error, ReadKind::Snapshot));
        assert!(pane.entries.is_empty());
    }

    #[test]
    fn child_errors_and_access_help_keep_partial_results() {
        let root = tempfile::tempdir().unwrap();
        let entry = FileEntry::from_path(root.path()).unwrap();
        let mut pane = Pane::new(1, Location::Local(root.path().into()));
        pane.entries = std::sync::Arc::new(vec![entry].into());
        for error in [
            AppError::new(AppErrorKind::NotFound, "child").at(root.path().join("missing")),
            AppError::new(AppErrorKind::PermissionDenied, "denied").at(root.path()),
        ] {
            assert!(!pane.fail_directory_read(&error, ReadKind::Snapshot));
            assert!(matches!(pane.loading, LoadState::Partial(_)));
            assert_eq!(pane.entries.len(), 1);
            assert_eq!(
                pane.access_denied,
                error.kind == AppErrorKind::PermissionDenied
            );
        }
    }
}
