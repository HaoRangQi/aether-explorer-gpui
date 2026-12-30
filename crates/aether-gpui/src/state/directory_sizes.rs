//! 当前详情选区的统计请求；任务代数与目录代数分别防止迟到结果回写。
use super::{Pane, directory_entries::DirectoryEntries};
use aether_core::{CancelToken, EntryKey, FileEntry, Location, RequestKey, fs::DirectorySize};
use std::{collections::HashSet, sync::Arc};
use tokio::sync::mpsc;

/// 一次目录交付共享一份原始快照。关闭估算无需重读磁盘，也不会取消详情精算。
pub(crate) struct DirectoryEstimates {
    original: Arc<DirectoryEntries>,
    requested: HashSet<usize>,
    queue: mpsc::Sender<usize>,
    cancel: CancelToken,
}

impl Drop for DirectoryEstimates {
    fn drop(&mut self) {
        self.cancel.cancel();
    }
}

impl Pane {
    /// 只接收渲染到的行。首项启动一个消费者；队列满时下一帧可重新申请。
    pub(crate) fn request_estimate(
        &mut self,
        index: usize,
    ) -> Option<(mpsc::Receiver<usize>, CancelToken)> {
        if self.directory_read_active
            || self.cancel.is_cancelled()
            || !self.entries.get(index).is_some_and(is_local_directory)
        {
            return None;
        }
        let mut worker = None;
        let estimates = self.estimates.get_or_insert_with(|| {
            let (queue, receiver) = mpsc::channel(128);
            let cancel = CancelToken::new();
            worker = Some((receiver, cancel.clone()));
            DirectoryEstimates {
                original: self.entries.clone(),
                requested: HashSet::new(),
                queue,
                cancel,
            }
        });
        if !estimates.requested.contains(&index) && estimates.queue.try_send(index).is_ok() {
            estimates.requested.insert(index);
        }
        worker
    }

    pub(crate) fn clear_estimates(&mut self) -> bool {
        let Some(estimates) = self.estimates.take() else {
            return false;
        };
        self.entries = estimates.original.clone();
        // 估算只在目录交付后运行。淘汰队列中携带旧大小的投影，避免重新打开后回写。
        self.projection_queue.reset();
        true
    }
}

#[derive(Clone, PartialEq, Eq)]
pub(crate) struct PreviewSizeKey {
    pub directory: RequestKey,
    // 与选区共享写时复制快照；相同数量的另一组键不能复用统计结果。
    pub entries: Arc<HashSet<EntryKey>>,
}

pub(crate) struct SizeRequest {
    pub id: u64,
    pub cancel: CancelToken,
}

#[derive(Default)]
pub(crate) struct PreviewSizes {
    key: Option<PreviewSizeKey>,
    generation: u64,
    cancel: CancelToken,
    result: Option<Result<DirectorySize, String>>,
}

impl PreviewSizes {
    pub fn start(&mut self, key: PreviewSizeKey) -> Option<SizeRequest> {
        if self.key.as_ref() == Some(&key) {
            return None;
        }
        self.clear();
        self.key = Some(key);
        self.cancel = CancelToken::new();
        Some(SizeRequest {
            id: self.generation,
            cancel: self.cancel.clone(),
        })
    }

    pub fn clear(&mut self) {
        if self.key.take().is_some() {
            self.generation = self.generation.wrapping_add(1);
        }
        self.cancel.cancel();
        self.result = None;
    }

    pub fn finish(&mut self, id: u64, result: Result<DirectorySize, String>) -> bool {
        if self.key.is_none() || self.generation != id || self.cancel.is_cancelled() {
            return false;
        }
        self.result = Some(result);
        true
    }

    pub fn is_loading(&self) -> bool {
        self.key.is_some() && self.result.is_none()
    }

    pub fn result(&self) -> Option<&Result<DirectorySize, String>> {
        self.result.as_ref()
    }

    #[cfg(all(feature = "visual-test", target_os = "macos"))]
    pub(crate) fn cancel_for_test(&self) -> CancelToken {
        self.cancel.clone()
    }
}

impl Drop for PreviewSizes {
    fn drop(&mut self) {
        self.cancel.cancel();
    }
}

pub(crate) fn is_local_directory(entry: &FileEntry) -> bool {
    entry.is_dir && !entry.is_symlink && matches!(entry.key.0, Location::Local(_))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pane_with_directory() -> Pane {
        let file = std::env::current_exe().unwrap();
        let dir = file.parent().unwrap();
        let mut pane = Pane::new(2, Location::Local(dir.into()));
        pane.entries = Arc::new(DirectoryEntries::from(vec![
            FileEntry::from_path(&file).unwrap(),
            FileEntry::from_path(dir).unwrap(),
        ]));
        pane
    }

    #[test]
    fn visible_directories_are_queued_once_after_delivery() {
        let mut pane = pane_with_directory();
        pane.begin(1);
        assert!(pane.request_estimate(1).is_none());
        assert!(!pane.finish_directory_read());
        assert!(pane.request_estimate(0).is_none());
        let (mut requests, cancel) = pane.request_estimate(1).unwrap();
        assert!(pane.request_estimate(1).is_none());
        assert_eq!(requests.try_recv().unwrap(), 1);
        assert!(requests.try_recv().is_err());
        Arc::make_mut(&mut pane.entries)
            .get_mut(1)
            .unwrap()
            .size_bytes = Some(23);
        let visible = pane.entries.clone();
        pane.begin(1);
        assert!(cancel.is_cancelled());
        assert!(Arc::ptr_eq(&visible, &pane.entries));
    }

    #[test]
    fn turning_off_estimates_restores_snapshot_without_cancelling_directory_or_details() {
        let mut pane = pane_with_directory();
        let original = pane.entries.clone();
        let mut preview = PreviewSizes::default();
        let details = preview.start(key(0)).unwrap();
        let (_, old) = pane.request_estimate(1).unwrap();
        Arc::make_mut(&mut pane.entries)
            .get_mut(1)
            .unwrap()
            .size_bytes = Some(23);
        assert!(pane.clear_estimates());
        assert!(Arc::ptr_eq(&original, &pane.entries));
        assert!(old.is_cancelled());
        assert!(!pane.cancel.is_cancelled());
        assert!(!details.cancel.is_cancelled());
        assert!(!pane.clear_estimates());
        let (_, current) = pane.request_estimate(1).unwrap();
        assert!(!current.is_cancelled());
        drop(pane);
        assert!(current.is_cancelled());
    }

    fn key(generation: u64) -> PreviewSizeKey {
        PreviewSizeKey {
            directory: aether_core::RequestKey {
                tab_id: 1,
                pane_id: 2,
                generation,
            },
            entries: Arc::new(HashSet::from([EntryKey(Location::Local("/folder".into()))])),
        }
    }

    #[test]
    fn equal_size_different_targets_restart_but_identical_keys_do_not() {
        let mut state = PreviewSizes::default();
        let mut current = key(2);
        let old = state.start(current.clone()).unwrap();
        assert!(state.start(current.clone()).is_none());
        assert!(state.start(key(2)).is_none());
        let entries = Arc::make_mut(&mut current.entries);
        entries.clear();
        entries.insert(EntryKey(Location::Local("/replacement".into())));
        let fresh = state.start(current).unwrap();
        assert!(old.cancel.is_cancelled());
        assert!(!state.finish(old.id, Ok(Default::default())));
        assert!(state.finish(fresh.id, Ok(Default::default())));
    }

    #[test]
    fn selection_changes_cancel_old_work_and_reject_late_results() {
        let mut state = PreviewSizes::default();
        let old = state.start(key(1)).unwrap();
        assert!(state.is_loading());
        assert!(state.start(key(1)).is_none());
        let current = state.start(key(2)).unwrap();
        assert!(old.cancel.is_cancelled());
        assert!(!state.finish(old.id, Ok(Default::default())));
        assert!(state.is_loading());
        assert!(state.finish(current.id, Ok(Default::default())));
        assert!(!state.is_loading());
        assert!(state.result().unwrap().is_ok());
    }

    #[test]
    fn clearing_and_dropping_a_preview_cancel_its_worker() {
        let mut state = PreviewSizes::default();
        let old = state.start(key(1)).unwrap();
        state.clear();
        assert!(old.cancel.is_cancelled());
        assert!(!state.is_loading());
        assert!(!state.finish(old.id, Ok(Default::default())));
        let current = state.start(key(1)).unwrap();
        drop(state);
        assert!(current.cancel.is_cancelled());
    }

    #[test]
    fn returning_to_a_previous_selection_does_not_accept_its_old_result() {
        let mut state = PreviewSizes::default();
        let old = state.start(key(1)).unwrap();
        state.start(key(2)).unwrap();
        let current = state.start(key(1)).unwrap();
        assert!(!state.finish(old.id, Err("old failure".into())));
        assert!(state.finish(current.id, Err("unreadable".into())));
        assert_eq!(state.result().unwrap().as_ref().unwrap_err(), "unreadable");
        assert!(!state.is_loading());
    }
}
