//! 只缓存用于呈现的选区索引与操作条件，不缓存文件对象、剪贴板或执行计划。
use super::{Pane, directory_entries::DirectoryEntries};
use aether_core::{EntryKey, FileEntry, Location};
use std::{
    collections::HashSet,
    rc::Rc,
    sync::{Arc, Weak},
};

#[derive(Default)]
pub(crate) struct SelectionInfo {
    entries: Weak<DirectoryEntries>,
    keys: Weak<HashSet<EntryKey>>,
    pub indices: Vec<usize>,
    pub folders: usize,
    pub file_bytes: Option<u64>,
    pub total_bytes: Option<u64>,
    pub allocated_bytes: Option<u64>,
    pub has_local_directory: bool,
    pub local: bool,
    pub copy_count: usize,
    pub movable: bool,
    pub renamable: bool,
    pub trashable: bool,
    pub previewable: bool,
    pub identified: bool,
}

impl SelectionInfo {
    pub fn can_copy(&self) -> bool {
        self.local && self.copy_count == self.indices.len()
    }

    pub fn can_collect(&self) -> bool {
        self.can_copy() && self.identified
    }
}

impl Pane {
    pub(crate) fn single_selected(&self) -> Option<&FileEntry> {
        if self.selection.targets().len() != 1 {
            return None;
        }
        let info = self.selection_info();
        let [index] = info.indices.as_slice() else {
            return None;
        };
        self.entries.get(*index)
    }

    pub(crate) fn selection_info(&self) -> Rc<SelectionInfo> {
        let mut cached = self.selection_info.borrow_mut();
        // 两份快照都通过 Arc::make_mut 修改；弱引用随替换或原地写入失效，
        // 又不会迫使流式交付为了保留旧快照复制整张目录表。
        let entries = Arc::downgrade(&self.entries);
        let keys = Arc::downgrade(self.selection.targets());
        if let Some(info) = &*cached
            && info.entries.ptr_eq(&entries)
            && info.keys.ptr_eq(&keys)
        {
            return info.clone();
        }
        let mut info = SelectionInfo {
            entries,
            keys,
            file_bytes: Some(0),
            total_bytes: Some(0),
            allocated_bytes: Some(0),
            local: true,
            movable: true,
            renamable: true,
            trashable: true,
            identified: true,
            ..Default::default()
        };
        let selected = self.selection.targets();
        if !selected.is_empty() {
            info.indices.reserve(selected.len().min(self.entries.len()));
            for (index, entry) in self.entries.iter().enumerate() {
                if selected.contains(&entry.key) {
                    info.indices.push(index);
                    info.folders += usize::from(entry.is_dir);
                    // 详情的回退值包含目录；本地普通目录仍由独立精算任务给出最终结果。
                    info.has_local_directory |= super::directory_sizes::is_local_directory(entry);
                    info.total_bytes = info
                        .total_bytes
                        .and_then(|n| n.checked_add(entry.size_bytes?));
                    info.allocated_bytes = info
                        .allocated_bytes
                        .and_then(|n| n.checked_add(entry.allocated_bytes?));
                    // 文件夹大小是异步估算值，不计入已选文件的精确大小。
                    if !entry.is_dir {
                        info.file_bytes = info.file_bytes.and_then(|sum| {
                            sum.checked_add(
                                entry.size_bytes.filter(|_| !entry.size_is_approximate)?,
                            )
                        });
                    }
                    info.local &= matches!(entry.key.0, Location::Local(_));
                    info.copy_count += usize::from(entry.capabilities.copy);
                    info.movable &= entry.capabilities.move_item;
                    info.renamable &= entry.capabilities.rename;
                    info.trashable &= entry.capabilities.trash;
                    info.previewable |= entry.capabilities.preview;
                    info.identified &= entry.identity.is_some();
                }
            }
        }
        // 遇到失效或跨层的键，不能把剩下的一部分当成整批提交。
        if info.indices.len() != selected.len() {
            info = SelectionInfo {
                entries: info.entries,
                keys: info.keys,
                ..Default::default()
            };
        }
        info.local &= !info.indices.is_empty();
        let info = Rc::new(info);
        *cached = Some(info.clone());
        info
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preview_tracks_a_single_target_mixed_totals_and_stale_keys() {
        let path = std::env::current_exe().unwrap();
        let dir = path.parent().unwrap();
        let mut pane = Pane::new(1, Location::Local(dir.into()));
        let mut file = FileEntry::from_path(&path).unwrap();
        let mut folder = FileEntry::from_path(dir).unwrap();
        file.size_bytes = Some(17);
        file.allocated_bytes = Some(32);
        folder.size_bytes = Some(42);
        folder.allocated_bytes = Some(64);
        let keys = [file.key.clone(), folder.key.clone()];
        Arc::make_mut(&mut pane.entries).extend([file, folder]);
        pane.selection.point(keys[0].clone());
        assert_eq!(pane.single_selected().map(|e| &e.key), Some(&keys[0]));
        assert!(!pane.selection_info().has_local_directory);
        pane.selection.all(&keys);
        assert!(pane.single_selected().is_none());
        let mixed = pane.selection_info();
        assert!(mixed.has_local_directory);
        assert_eq!(mixed.file_bytes, Some(17));
        assert_eq!(mixed.total_bytes, Some(59));
        assert_eq!(mixed.allocated_bytes, Some(96));
        let folder = Arc::make_mut(&mut pane.entries).get_mut(1).unwrap();
        folder.is_symlink = true;
        folder.allocated_bytes = None;
        folder.size_bytes = Some(u64::MAX);
        let changed = pane.selection_info();
        assert!(!changed.has_local_directory);
        assert_eq!(changed.total_bytes, None);
        assert_eq!(changed.allocated_bytes, None);
        let missing = EntryKey(Location::Local(dir.join("not-in-snapshot")));
        pane.selection.all(&[keys[0].clone(), missing.clone()]);
        assert!(pane.selection_info().indices.is_empty());
        assert!(pane.single_selected().is_none());
        pane.selection.all(&[missing]);
        assert!(pane.single_selected().is_none());
    }

    #[test]
    fn file_total_requires_exact_sizes_and_never_wraps() {
        let path = std::env::current_exe().unwrap();
        for (size, approximate, expected) in [
            (Some(10), false, Some(14)),
            (None, false, None),
            (Some(10), true, None),
            (Some(u64::MAX), false, None),
        ] {
            let mut pane = Pane::new(1, Location::Local(path.parent().unwrap().to_owned()));
            let mut first = FileEntry::from_path(&path).unwrap();
            first.size_bytes = Some(4);
            let mut second = first.clone();
            second.key = EntryKey(Location::Local(path.with_extension("example")));
            second.size_bytes = size;
            second.size_is_approximate = approximate;
            pane.selection.all(&[first.key.clone(), second.key.clone()]);
            Arc::make_mut(&mut pane.entries).extend([first, second]);
            assert_eq!(pane.selection_info().file_bytes, expected);
        }
    }

    #[test]
    fn selection_info_tracks_keys_and_directory_snapshots_in_entry_order() {
        let path = std::env::current_exe().unwrap();
        let mut pane = Pane::new(1, Location::Local(path.parent().unwrap().to_owned()));
        let first = FileEntry::from_path(&path).unwrap();
        let mut second = FileEntry::from_path(path.parent().unwrap()).unwrap();
        second.capabilities.copy = false;
        second.capabilities.trash = false;
        second.identity = None;
        pane.selection.all(&[second.key.clone(), first.key.clone()]);
        let empty = pane.selection_info();
        assert!(empty.indices.is_empty() && !empty.local);
        Arc::make_mut(&mut pane.entries).extend([first, second]);
        let both = pane.selection_info();
        assert!(Rc::ptr_eq(&both, &pane.selection_info()));
        assert_eq!(both.indices, [0, 1]);
        assert_eq!(both.copy_count, 1);
        assert_eq!(both.folders, 1);
        assert_eq!(both.file_bytes, pane.entries[0].size_bytes);
        assert!(!both.can_collect());
        assert!(both.local && !both.trashable && !both.identified);
        pane.selection.selected_mut().remove(&pane.entries[1].key);
        let single = pane.selection_info();
        assert_eq!(single.indices, [0]);
        assert!(single.identified && single.trashable);
        assert!(single.can_collect());
        assert_eq!(single.folders, 0);
        Arc::make_mut(&mut pane.entries)
            .get_mut(0)
            .unwrap()
            .identity = None;
        assert!(!pane.selection_info().identified);
        assert!(!pane.selection_info().can_collect());
        pane.selection.clear();
        assert!(pane.selection_info().indices.is_empty());
    }
}
