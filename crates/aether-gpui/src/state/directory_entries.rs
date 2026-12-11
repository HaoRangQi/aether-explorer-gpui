//! 共享已完成的条目块，流式追加只对未满末块执行有界写时复制。
use super::filename_match::{NameKey, choose_index};
use aether_core::FileEntry;
use std::{
    ops::Index,
    sync::{Arc, OnceLock},
};

const CHUNK_SIZE: usize = 64;

#[derive(Clone, Debug, Default)]
pub struct DirectoryEntries {
    chunks: Vec<Arc<EntryChunk>>,
    len: usize,
}

#[derive(Clone, Debug)]
struct EntryChunk {
    entries: Vec<FileEntry>,
    name_keys: OnceLock<Vec<NameKey>>,
}

impl EntryChunk {
    fn name_keys(&self) -> &[NameKey] {
        self.name_keys.get_or_init(|| {
            self.entries
                .iter()
                .map(|entry| NameKey::new(&entry.display_name))
                .collect()
        })
    }
}

impl DirectoryEntries {
    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn get(&self, index: usize) -> Option<&FileEntry> {
        self.chunks
            .get(index / CHUNK_SIZE)?
            .entries
            .get(index % CHUNK_SIZE)
    }

    pub(crate) fn get_mut(&mut self, index: usize) -> Option<&mut FileEntry> {
        let chunk = self.chunks.get_mut(index / CHUNK_SIZE)?;
        let chunk = Arc::make_mut(chunk);
        chunk.name_keys.take();
        chunk.entries.get_mut(index % CHUNK_SIZE)
    }

    pub fn iter(&self) -> impl DoubleEndedIterator<Item = &FileEntry> {
        self.chunks.iter().flat_map(|chunk| chunk.entries.iter())
    }

    pub(crate) fn prepare_typeahead(&self) {
        for chunk in &self.chunks {
            chunk.name_keys();
        }
    }

    #[cfg(test)]
    fn name_key(&self, index: usize) -> &NameKey {
        &self.chunks[index / CHUNK_SIZE].name_keys()[index % CHUNK_SIZE]
    }

    /// 后台已准备的流式块直接共享；不足整块时只复制至多 64 项派生键。
    pub(crate) fn append_prepared(&mut self, batch: Self) {
        for source in batch.chunks {
            let mut offset = 0;
            while offset < source.entries.len() {
                if self.len.is_multiple_of(CHUNK_SIZE) && offset == 0 {
                    self.len += source.entries.len();
                    self.chunks.push(source.clone());
                    break;
                }
                let target = Arc::make_mut(self.chunks.last_mut().unwrap());
                let count = (CHUNK_SIZE - target.entries.len()).min(source.entries.len() - offset);
                let mut keys = target.name_keys().to_vec();
                keys.extend_from_slice(&source.name_keys()[offset..offset + count]);
                target
                    .entries
                    .extend_from_slice(&source.entries[offset..offset + count]);
                target.name_keys = OnceLock::from(keys);
                self.len += count;
                offset += count;
                if offset < source.entries.len() && self.len.is_multiple_of(CHUNK_SIZE) {
                    let entries = source.entries[offset..].to_vec();
                    let keys = source.name_keys()[offset..].to_vec();
                    self.len += entries.len();
                    self.chunks.push(Arc::new(EntryChunk {
                        entries,
                        name_keys: OnceLock::from(keys),
                    }));
                    break;
                }
            }
        }
    }

    pub(crate) fn typeahead_index(
        &self,
        visible: &[usize],
        current: Option<usize>,
        query: &str,
        cycling: bool,
    ) -> Option<usize> {
        choose_index(visible.len(), current, query, cycling, |index| {
            let entry = visible[index];
            // 可见快照由后台准备；按键路径不生成尚未就绪的派生键。
            self.chunks[entry / CHUNK_SIZE]
                .name_keys
                .get()
                .map(|keys| &keys[entry % CHUNK_SIZE])
        })
    }
}

impl Index<usize> for DirectoryEntries {
    type Output = FileEntry;

    fn index(&self, index: usize) -> &Self::Output {
        self.get(index)
            .expect("directory entry index out of bounds")
    }
}

impl Extend<FileEntry> for DirectoryEntries {
    fn extend<T: IntoIterator<Item = FileEntry>>(&mut self, entries: T) {
        let mut entries = entries.into_iter().peekable();
        while entries.peek().is_some() {
            if self.len.is_multiple_of(CHUNK_SIZE) {
                self.chunks.push(Arc::new(EntryChunk {
                    entries: Vec::with_capacity(CHUNK_SIZE),
                    name_keys: OnceLock::new(),
                }));
            }
            // 除末块外每块恰好 64 项，维持 O(1) 下标访问和稳定的前缀。
            let chunk = Arc::make_mut(self.chunks.last_mut().unwrap());
            chunk.name_keys.take();
            let previous_len = chunk.entries.len();
            chunk
                .entries
                .extend(entries.by_ref().take(CHUNK_SIZE - previous_len));
            self.len += chunk.entries.len() - previous_len;
        }
    }
}

impl From<Vec<FileEntry>> for DirectoryEntries {
    fn from(entries: Vec<FileEntry>) -> Self {
        let mut result = Self {
            chunks: Vec::with_capacity(entries.len().div_ceil(CHUNK_SIZE)),
            len: 0,
        };
        result.extend(entries);
        result.prepare_typeahead();
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn size_enrichment_copies_only_the_changed_block() {
        let entry = FileEntry::from_path(&std::env::current_exe().unwrap()).unwrap();
        let before = DirectoryEntries::from(vec![entry; 130]);
        let mut after = before.clone();
        let original = before[64].size_bytes;
        after.get_mut(64).unwrap().size_bytes = Some(17);
        assert_eq!(before[64].size_bytes, original);
        assert_eq!(after[64].size_bytes, Some(17));
        assert!(Arc::ptr_eq(&before.chunks[0], &after.chunks[0]));
        assert!(!Arc::ptr_eq(&before.chunks[1], &after.chunks[1]));
        assert!(Arc::ptr_eq(&before.chunks[2], &after.chunks[2]));
        assert!(after.get_mut(130).is_none());
    }

    #[test]
    fn filename_keys_follow_shared_chunks_and_invalidate_changed_names() {
        let mut entry = FileEntry::from_path(&std::env::current_exe().unwrap()).unwrap();
        entry.display_name = "项目说明.md".to_owned();
        let before = DirectoryEntries::from(vec![entry; 130]);
        before.prepare_typeahead();
        let mut after = before.clone();
        assert!(std::ptr::eq(before.name_key(64), after.name_key(64)));
        after.get_mut(64).unwrap().display_name = "重庆报告.md".to_owned();
        after.prepare_typeahead();
        assert!(std::ptr::eq(before.name_key(0), after.name_key(0)));
        assert!(!std::ptr::eq(before.name_key(64), after.name_key(64)));
        assert!(std::ptr::eq(before.name_key(128), after.name_key(128)));
        assert_eq!(before.typeahead_index(&[64], None, "xm", false), Some(0));
        assert_eq!(after.typeahead_index(&[64], None, "xm", false), None);
        assert_eq!(after.typeahead_index(&[64], None, "cq", false), Some(0));
        after.extend([before[0].clone()]);
        after.prepare_typeahead();
        assert_eq!(
            after.typeahead_index(&[130, 64], None, "xm", false),
            Some(0)
        );
        assert!(std::ptr::eq(before.name_key(0), after.name_key(0)));
    }

    #[test]
    fn keyboard_lookup_never_prepares_an_unready_chunk() {
        let mut entry = FileEntry::from_path(&std::env::current_exe().unwrap()).unwrap();
        entry.display_name = "项目说明.md".to_owned();
        let mut entries = DirectoryEntries::default();
        entries.extend([entry]);
        assert!(entries.chunks[0].name_keys.get().is_none());
        assert_eq!(entries.typeahead_index(&[0], None, "xm", false), None);
        assert!(entries.chunks[0].name_keys.get().is_none());
        entries.prepare_typeahead();
        assert_eq!(entries.typeahead_index(&[0], None, "xm", false), Some(0));
    }

    #[test]
    fn prepared_stream_batches_keep_alignment_and_visible_order_without_retransliteration() {
        let mut entry = FileEntry::from_path(&std::env::current_exe().unwrap()).unwrap();
        entry.display_name = "项目说明.md".to_owned();
        for length in [0, 1, 63, 64, 65, 127] {
            let mut entries = DirectoryEntries::from(vec![entry.clone(); length]);
            let mut renamed = entry.clone();
            renamed.display_name = "重庆.md".to_owned();
            let batch = DirectoryEntries::from(vec![renamed; 130]);
            entries.append_prepared(batch);
            assert_eq!(entries.len(), length + 130);
            assert!(
                entries
                    .chunks
                    .iter()
                    .all(|chunk| chunk.name_keys.get().is_some())
            );
            assert_eq!(
                entries.typeahead_index(&[length, length + 129], None, "cq", false),
                Some(0)
            );
            assert_eq!(
                entries.typeahead_index(&[length + 129, length], Some(0), "cq", true),
                Some(1)
            );
            if length != 0 {
                assert_eq!(
                    entries.typeahead_index(&[length, 0], None, "xm", false),
                    Some(1)
                );
            }
        }
    }
}
