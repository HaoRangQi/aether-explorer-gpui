use super::{Counts, Filter};
use aether_core::{CancelToken, FileEntry};
use std::{
    collections::{HashSet, VecDeque},
    os::unix::fs::MetadataExt,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

#[derive(Clone, Debug, Default)]
pub(crate) struct Stats {
    pub directories: usize,
    pub examined: usize,
    pub inaccessible: usize,
    pub first_denied: Option<PathBuf>,
    pub counts: Counts,
}

pub(crate) enum Event {
    Batch(Vec<FileEntry>, Stats),
    Progress(Stats),
    Finished(Stats),
}

/// 按目录枚举真实文件；不跟随符号链接，挂载别名按目录身份去重。
pub(crate) fn scan(
    root: &Path,
    filter: Filter,
    hidden: bool,
    cancel: &CancelToken,
    mut send: impl FnMut(Event) -> bool,
) {
    let mut pending = VecDeque::from([root.to_owned()]);
    let mut visited = HashSet::new();
    let mut stats = Stats::default();
    let mut batch = Vec::with_capacity(64);
    let mut last_progress = Instant::now();
    while let Some(directory) = pending.pop_front() {
        if cancel.is_cancelled() {
            break;
        }
        let metadata = match std::fs::metadata(&directory) {
            Ok(metadata) => metadata,
            Err(_) => {
                stats.inaccessible += 1;
                continue;
            }
        };
        if !visited.insert((metadata.dev(), metadata.ino())) {
            continue;
        }
        let children = match std::fs::read_dir(&directory) {
            Ok(children) => children,
            Err(error) => {
                stats.inaccessible += 1;
                if error.kind() == std::io::ErrorKind::PermissionDenied
                    && stats.first_denied.is_none()
                {
                    stats.first_denied = Some(directory);
                }
                continue;
            }
        };
        stats.directories += 1;
        for child in children {
            if cancel.is_cancelled() {
                break;
            }
            let Ok(child) = child else {
                stats.inaccessible += 1;
                continue;
            };
            if !hidden && child.file_name().as_encoded_bytes().starts_with(b".") {
                continue;
            }
            let path = child.path();
            let Ok(entry) = FileEntry::from_path(&path) else {
                stats.inaccessible += 1;
                continue;
            };
            stats.examined += 1;
            stats.counts.add(&entry);
            if child.file_type().is_ok_and(|kind| kind.is_dir()) {
                pending.push_back(path);
            }
            if filter.matches(&entry) {
                batch.push(entry);
            }
            if batch.len() == 64 && !send(Event::Batch(std::mem::take(&mut batch), stats.clone())) {
                return;
            }
            if last_progress.elapsed() >= Duration::from_millis(200) {
                if !batch.is_empty()
                    && !send(Event::Batch(std::mem::take(&mut batch), stats.clone()))
                {
                    return;
                }
                if !send(Event::Progress(stats.clone())) {
                    return;
                }
                last_progress = Instant::now();
            }
        }
    }
    if !batch.is_empty() && !send(Event::Batch(batch, stats.clone())) {
        return;
    }
    send(Event::Finished(stats));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn recursive_results_retain_paths_and_do_not_follow_symlink_cycles() {
        let root =
            std::env::temp_dir().join(format!("aether-category-scan-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(root.join("a/b")).unwrap();
        std::fs::write(root.join("a/one.jpg"), []).unwrap();
        std::fs::write(root.join("a/b/two.png"), []).unwrap();
        std::fs::write(root.join("a/b/note.txt"), []).unwrap();
        std::os::unix::fs::symlink(&root, root.join("a/b/loop")).unwrap();
        let mut paths = Vec::new();
        scan(
            &root,
            Filter::Kind(super::super::Kind::Images),
            false,
            &CancelToken::new(),
            |event| {
                if let Event::Batch(entries, _) = event {
                    paths.extend(entries.into_iter().map(|entry| entry.path));
                }
                true
            },
        );
        paths.sort();
        assert_eq!(
            paths,
            vec![root.join("a/b/two.png"), root.join("a/one.jpg")]
        );
        std::fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn cancelled_scan_finishes_without_reading_entries() {
        let cancel = CancelToken::new();
        cancel.cancel();
        let mut finished = false;
        scan(
            Path::new("/"),
            Filter::Family(super::super::Family::Media),
            true,
            &cancel,
            |event| {
                if let Event::Finished(stats) = event {
                    assert_eq!(stats.examined, 0);
                    finished = true;
                }
                true
            },
        );
        assert!(finished);
    }
}
