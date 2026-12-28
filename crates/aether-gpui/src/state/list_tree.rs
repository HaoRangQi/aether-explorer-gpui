//! 展开内容只参与列表坐标计算。根投影、选区与文件命令始终只看地址栏这一层。
use super::{
    Pane, Tab, ViewMode,
    directory_entries::DirectoryEntries,
    projection::{Group, Row, Sort},
};
use aether_core::{CancelToken, EntryKey, FileEntry, Location, ObjectIdentity};
use std::{
    collections::{BTreeMap, HashMap},
    path::{Path, PathBuf},
};
#[cfg(test)]
mod tests;

#[derive(Default)]
pub(crate) struct ListTree {
    pub focus: Option<EntryKey>,
    pub roots: Layer,
    pub probes: HashMap<PathBuf, (ObjectIdentity, bool)>,
    pub options: Option<(Sort, bool, bool)>,
}

// 每个展开点只占一个槽位，十万行平面列表无需复制或逐帧遍历。
#[derive(Default)]
pub(crate) struct Layer(BTreeMap<usize, Branch>);

#[derive(Default)]
pub(crate) struct Contents {
    pub entries: DirectoryEntries,
    pub order: Vec<usize>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Notice {
    Loading,
    Empty,
    Failed,
    Partial,
    Unwatched,
}

pub(crate) struct Branch {
    pub folder: FileEntry,
    pub cancel: CancelToken,
    pub contents: Contents,
    pub notice: Option<Notice>,
    children: Layer,
}

impl Drop for Branch {
    fn drop(&mut self) {
        self.cancel.cancel();
    }
}

pub(crate) enum Line<'a> {
    Root(usize),
    Child {
        entries: &'a DirectoryEntries,
        index: usize,
        slot: usize,
        depth: usize,
    },
    Status(&'a FileEntry, Notice, usize),
}

impl Layer {
    fn extra(&self) -> usize {
        self.0.values().map(Branch::len).sum()
    }

    fn line<'a>(
        &'a self,
        mut row: usize,
        depth: usize,
        contents: Option<&'a Contents>,
    ) -> Option<Line<'a>> {
        for (&slot, branch) in self.0.range(..row) {
            if slot >= row {
                break;
            }
            let offset = row - slot - 1;
            let len = branch.len();
            if offset < len {
                if let Some(notice) = branch.notice
                    && offset == len - 1
                {
                    return Some(Line::Status(&branch.folder, notice, depth + 1));
                }
                return branch
                    .children
                    .line(offset, depth + 1, Some(&branch.contents));
            }
            row -= len;
        }
        match contents {
            None => Some(Line::Root(row)),
            Some(c) => Some(Line::Child {
                entries: &c.entries,
                index: *c.order.get(row)?,
                slot: row,
                depth,
            }),
        }
    }

    fn parent_mut(&mut self, path: &Path) -> &mut Self {
        let ancestor = self.0.iter().find_map(|(&i, b)| {
            (path != b.folder.path && path.starts_with(&b.folder.path)).then_some(i)
        });
        match ancestor {
            Some(i) => self.0.get_mut(&i).unwrap().children.parent_mut(path),
            None => self,
        }
    }

    pub fn branch_mut(&mut self, path: &Path) -> Option<&mut Branch> {
        self.parent_mut(path)
            .0
            .values_mut()
            .find(|b| b.folder.path == path)
    }

    pub fn branch(&self, path: &Path) -> Option<&Branch> {
        let branch = self.0.values().find(|b| path.starts_with(&b.folder.path))?;
        if path == branch.folder.path {
            Some(branch)
        } else {
            branch.children.branch(path)
        }
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn refresh(&mut self, jobs: &mut Vec<(FileEntry, CancelToken)>) {
        for branch in self.0.values_mut() {
            branch.cancel.cancel();
            branch.cancel = CancelToken::new();
            jobs.push((branch.folder.clone(), branch.cancel.clone()));
            branch.children.refresh(jobs);
        }
    }

    // 排序或目录刷新后按路径和对象身份找回展开点，不把旧行号套给新对象。
    pub fn align(&mut self, entries: &DirectoryEntries, order: &[usize]) {
        if self.0.is_empty() {
            return;
        }
        let mut old: HashMap<_, _> = std::mem::take(&mut self.0)
            .into_values()
            .map(|b| (b.folder.path.clone(), b))
            .collect();
        for (slot, &i) in order.iter().enumerate() {
            let entry = &entries[i];
            if let Some(b) = old.remove(&entry.path)
                && same_entry(&b.folder, entry)
            {
                self.0.insert(slot, b);
            }
            if old.is_empty() {
                break;
            }
        }
    }
}

pub(crate) fn same_entry(a: &FileEntry, b: &FileEntry) -> bool {
    a.key == b.key
        && a.identity
            .as_ref()
            .zip(b.identity.as_ref())
            .is_some_and(|(a, b)| a.same_object(b))
}

impl Branch {
    fn len(&self) -> usize {
        self.contents.order.len() + self.children.extra() + usize::from(self.notice.is_some())
    }

    pub fn replace(&mut self, contents: Contents, notice: Option<Notice>) {
        self.children.align(&contents.entries, &contents.order);
        self.notice = notice.or_else(|| contents.order.is_empty().then_some(Notice::Empty));
        self.contents = contents;
    }
}

impl ListTree {
    pub fn expandable(&self, entry: &FileEntry) -> bool {
        self.probes.get(&entry.path).is_some_and(|(id, ok)| {
            *ok && entry
                .identity
                .as_ref()
                .is_some_and(|other| id.same_object(other))
        })
    }

    pub fn collapse(&mut self, folder: &FileEntry) {
        self.roots
            .parent_mut(&folder.path)
            .0
            .retain(|_, b| b.folder.path != folder.path);
        if let Some(EntryKey(Location::Local(path))) = &self.focus
            && path.starts_with(&folder.path)
        {
            self.focus = Some(folder.key.clone());
        }
        self.probes
            .retain(|p, _| p == &folder.path || !p.starts_with(&folder.path));
    }

    fn insert(&mut self, folder: FileEntry, slot: usize) -> CancelToken {
        let cancel = CancelToken::new();
        self.roots.parent_mut(&folder.path).0.insert(
            slot,
            Branch {
                folder,
                cancel: cancel.clone(),
                contents: Contents::default(),
                notice: Some(Notice::Loading),
                children: Layer::default(),
            },
        );
        cancel
    }
}

impl Tab {
    pub fn tree_enabled(&self, index: usize) -> bool {
        let pane = &self.panes[index];
        let browser = self.browser_for(index);
        let local = match &pane.location {
            #[cfg(windows)]
            Location::Local(path) => aether_platform::volumes::is_drive_path(path),
            #[cfg(target_os = "macos")]
            Location::Local(_) => true,
            _ => false,
        };
        local
            && self.mode_for(index) == ViewMode::List
            && pane.category_scope.is_none()
            && pane.category_filter.is_none()
            && !pane.reveal_hidden
            && pane.result_reveal.is_none()
            && browser.group == Group::None
            && self.browsers[pane.browser_index].file_view.is_none()
            && browser.query.is_empty()
    }
}

impl Pane {
    // 同路径不代表同一个对象；监听刷新时，不能把旧勾选交给新文件。
    pub(crate) fn selection_replaced(&self, next: &DirectoryEntries) -> bool {
        // 重新打开的标签只保存选区键，没有旧目录快照。首次交付由 retain_visible 核对键。
        if self.entries.is_empty()
            || self.selection.targets().is_empty()
            || matches!(
                self.location,
                Location::Remote { .. } | Location::Snapshot(_)
            )
        {
            return false;
        }
        let mut prior: HashMap<_, _> = self
            .entries
            .iter()
            .filter(|e| self.selection.targets().contains(&e.key))
            .map(|e| (&e.key, e))
            .collect();
        if prior.len() != self.selection.targets().len() {
            return true;
        }
        for entry in next.iter() {
            if let Some(old) = prior.remove(&entry.key)
                && !same_entry(old, entry)
            {
                return true;
            }
            if prior.is_empty() {
                return false;
            }
        }
        !prior.is_empty()
    }

    pub(crate) fn list_len(&self) -> usize {
        self.projected.rows.len() + self.tree.roots.extra()
    }

    pub(crate) fn line(&self, row: usize) -> Option<Line<'_>> {
        self.tree.roots.line(row, 0, None)
    }

    pub(crate) fn list_entry(&self, row: usize) -> Option<&FileEntry> {
        match self.line(row)? {
            Line::Root(i) => match self.projected.rows.get(i)? {
                Row::Entry(index) => self.entries.get(*index),
                _ => None,
            },
            Line::Child { entries, index, .. } => entries.get(index),
            Line::Status(..) => None,
        }
    }

    pub(crate) fn list_position(&self, key: &EntryKey) -> Option<usize> {
        let (offset, slot, layer) = if let Location::Local(path) = &key.0
            && let Some(branch) = path.parent().and_then(|p| self.tree.roots.branch(p))
        {
            let c = &branch.contents;
            let slot = c.order.iter().position(|&i| c.entries[i].key == *key)?;
            (
                self.list_position(&branch.folder.key)? + 1,
                slot,
                &branch.children,
            )
        } else {
            let slot = self
                .projected
                .rows
                .iter()
                .position(|r| matches!(r,Row::Entry(i) if self.entries[*i].key == *key))?;
            (0, slot, &self.tree.roots)
        };
        Some(offset + slot + layer.0.range(..slot).map(|(_, b)| b.len()).sum::<usize>())
    }

    pub(crate) fn browse(&mut self, key: EntryKey) {
        self.selection.clear();
        self.tree.focus = Some(key);
    }

    pub(crate) fn browsed(&self) -> Option<&FileEntry> {
        if !self.selection.selected.is_empty() {
            return None;
        }
        self.list_entry(self.list_position(self.tree.focus.as_ref()?)?)
    }

    pub(crate) fn expand(&mut self, entry: &FileEntry) -> Option<CancelToken> {
        let row = self.list_position(&entry.key)?;
        if !same_entry(self.list_entry(row)?, entry) {
            return None;
        }
        let slot = match self.line(row)? {
            Line::Root(slot) | Line::Child { slot, .. } => slot,
            Line::Status(..) => return None,
        };
        Some(self.tree.insert(entry.clone(), slot))
    }
}
