//! 当前详情选区的统计请求；任务代数与目录代数分别防止迟到结果回写。
use aether_core::{CancelToken, EntryKey, FileEntry, Location, RequestKey, fs::DirectorySize};

#[derive(Clone, PartialEq, Eq)]
pub(crate) struct PreviewSizeKey {
    pub directory: RequestKey,
    pub entries: Vec<EntryKey>,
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

    fn key(generation: u64) -> PreviewSizeKey {
        PreviewSizeKey {
            directory: aether_core::RequestKey {
                tab_id: 1,
                pane_id: 2,
                generation,
            },
            entries: vec![aether_core::EntryKey(aether_core::Location::Local(
                "/folder".into(),
            ))],
        }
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
