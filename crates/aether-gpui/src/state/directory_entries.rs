//! 共享已完成的条目块，流式追加只对未满末块执行有界写时复制。
use aether_core::FileEntry;
use std::{ops::Index, sync::Arc};

const CHUNK_SIZE: usize = 64;

#[derive(Clone, Debug, Default)]
pub struct DirectoryEntries {
    chunks: Vec<Arc<Vec<FileEntry>>>,
    len: usize,
}

impl DirectoryEntries {
    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn get(&self, index: usize) -> Option<&FileEntry> {
        self.chunks.get(index / CHUNK_SIZE)?.get(index % CHUNK_SIZE)
    }

    pub(crate) fn get_mut(&mut self, index: usize) -> Option<&mut FileEntry> {
        let chunk = self.chunks.get_mut(index / CHUNK_SIZE)?;
        Arc::make_mut(chunk).get_mut(index % CHUNK_SIZE)
    }

    pub fn iter(&self) -> impl DoubleEndedIterator<Item = &FileEntry> {
        self.chunks.iter().flat_map(|chunk| chunk.iter())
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
                self.chunks.push(Arc::new(Vec::with_capacity(CHUNK_SIZE)));
            }
            // 除末块外每块恰好 64 项，维持 O(1) 下标访问和稳定的前缀。
            let chunk = Arc::make_mut(self.chunks.last_mut().unwrap());
            let previous_len = chunk.len();
            chunk.extend(entries.by_ref().take(CHUNK_SIZE - previous_len));
            self.len += chunk.len() - previous_len;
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
}
