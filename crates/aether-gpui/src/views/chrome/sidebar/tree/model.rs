//! 导航树只保存展开与交付状态，文件身份与读取仍使用 Core。
use aether_core::{CancelToken, FileEntry};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
};

#[derive(Default)]
pub(crate) struct NavigationTree {
    pub root: Option<PathBuf>,
    pub branches: HashMap<PathBuf, Branch>,
    generation: u64,
}

pub(crate) struct Branch {
    pub entries: Vec<FileEntry>,
    pub loading: bool,
    pub error: Option<String>,
    generation: u64,
    cancel: CancelToken,
}
impl Drop for Branch {
    fn drop(&mut self) {
        self.cancel.cancel();
    }
}

impl NavigationTree {
    pub fn begin(&mut self, path: PathBuf) -> (u64, CancelToken) {
        self.collapse(&path);
        self.generation += 1;
        let cancel = CancelToken::new();
        self.branches.insert(
            path,
            Branch {
                entries: Vec::new(),
                loading: true,
                error: None,
                generation: self.generation,
                cancel: cancel.clone(),
            },
        );
        (self.generation, cancel)
    }
    pub fn collapse(&mut self, path: &Path) {
        self.branches.retain(|key, _| !key.starts_with(path));
    }
    pub fn finish(&mut self, path: &Path, generation: u64, result: Result<Vec<FileEntry>, String>) {
        let Some(branch) = self
            .branches
            .get_mut(path)
            .filter(|branch| branch.generation == generation && !branch.cancel.is_cancelled())
        else {
            return;
        };
        branch.loading = false;
        match result {
            Ok(entries) => branch.entries = entries,
            Err(error) => branch.error = Some(error),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collapse_cancels_descendants_and_rejects_late_results() {
        let mut tree = NavigationTree::default();
        let path = PathBuf::from("/root");
        let (generation, cancel) = tree.begin(path.clone());
        let (_, child) = tree.begin(path.join("child"));
        let (_, other) = tree.begin(PathBuf::from("/other"));
        tree.collapse(&path);
        tree.finish(&path, generation, Ok(vec![]));
        assert!(cancel.is_cancelled() && child.is_cancelled());
        assert!(!other.is_cancelled());
        assert!(!tree.branches.contains_key(&path));
    }
    #[test]
    fn retry_only_accepts_the_new_generation() {
        let mut tree = NavigationTree::default();
        let path = PathBuf::from("/root");
        let (old, cancel) = tree.begin(path.clone());
        let (current, _) = tree.begin(path.clone());
        tree.finish(&path, old, Err("old error".into()));
        assert!(tree.branches[&path].loading);
        assert!(cancel.is_cancelled());
        tree.finish(&path, current, Err("Permission denied".into()));
        assert_eq!(
            tree.branches[&path].error.as_deref(),
            Some("Permission denied")
        );
        let (retry, _) = tree.begin(path.clone());
        tree.finish(&path, retry, Ok(vec![]));
        assert!(!tree.branches[&path].loading);
        assert!(tree.branches[&path].error.is_none());
    }
}
