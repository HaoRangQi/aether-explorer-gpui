//! 目录快照独立于插件、授权和源文件的生命周期。只保留名称、大小和索引，不持有文件句柄。
use aether_plugin_protocol::{
    directory::{DirectoryLayout, DirectorySource, EntryType},
    ipc::TableUpdate,
};
use std::{
    collections::HashMap,
    fmt,
    hash::{Hash, Hasher},
    sync::Arc,
};
use uuid::Uuid;

const MAX_NODES: usize = 20_000;
const MAX_DEPTH: usize = 64;

pub type DirectoryResult = Result<SnapshotItem, DirectoryIssue>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DirectoryIssue {
    Schema,
    InvalidRow(usize),
    Ambiguous(usize),
    Limit,
}

struct Node {
    name: String,
    kind: EntryType,
    parent: Option<usize>,
    children: Vec<usize>,
    row: Option<usize>,
    size: u64,
    packed: Option<u64>,
}

struct Index {
    id: Uuid,
    layout: DirectoryLayout,
    nodes: Vec<Node>,
    by_row: Vec<usize>,
}

/// 同一快照内按节点定位，重复文件名不是同一个文件。新任务永不复用旧身份。
#[derive(Clone)]
pub struct SnapshotItem {
    index: Arc<Index>,
    id: usize,
}

impl PartialEq for SnapshotItem {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id && self.index.id == other.index.id
    }
}
impl Eq for SnapshotItem {}
impl Hash for SnapshotItem {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.index.id.hash(state);
        self.id.hash(state);
    }
}
impl fmt::Debug for SnapshotItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "snapshot:{}:{}", self.index.id, self.id)
    }
}

fn valid_leaf(name: &str) -> bool {
    (1..=255).contains(&name.len())
        && name.trim() == name
        && name != "."
        && name != ".."
        && !name.chars().any(|c| {
            c.is_control()
                || matches!(c, '\\' | ':' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
        })
}

impl SnapshotItem {
    pub(super) fn stable_key(&self) -> String {
        format!("snapshot:{}:{}", self.index.id, self.id)
    }

    pub fn file_entry(&self) -> super::FileEntry {
        use super::{EntryCapabilities, EntryKey, FileEntry, FileKind, Location};
        let kind = match self.kind() {
            EntryType::Directory => FileKind::Directory,
            EntryType::File => FileKind::File,
            EntryType::Link => FileKind::Symlink,
        };
        let is_dir = kind == FileKind::Directory;
        FileEntry {
            key: EntryKey(Location::Snapshot(self.clone())),
            // 绝不把归档中的字符串当成本地可操作路径。
            path: Default::default(),
            name: self.name().into(),
            display_name: self.name().into(),
            kind,
            is_dir,
            is_symlink: kind == FileKind::Symlink,
            size_bytes: Some(self.size()),
            size_is_approximate: false,
            allocated_bytes: None,
            modified: None,
            created: None,
            added: None,
            last_opened: None,
            capabilities: EntryCapabilities {
                read_children: is_dir,
                ..Default::default()
            },
            identity: None,
        }
    }

    pub fn build(
        title: &str,
        source: &DirectorySource,
        table: &TableUpdate,
    ) -> Result<Self, DirectoryIssue> {
        if table.offset != 0 || !table.complete || table.rows.len() > 10_000 {
            return Err(DirectoryIssue::Schema);
        }
        let columns = source
            .columns(&table.columns)
            .ok_or(DirectoryIssue::Schema)?;
        let mut by_row = Vec::with_capacity(table.rows.len());
        let mut nodes = Vec::with_capacity(table.rows.len() + 1);
        let empty = columns.has_packed_size().then_some(0);
        nodes.push(Node {
            name: title.to_owned(),
            kind: EntryType::Directory,
            parent: None,
            children: Vec::new(),
            row: None,
            size: 0,
            packed: empty,
        });
        // 借用表格中的路径片段建索引，只为最终节点保存一份叶名。不能把链接当成路径前缀。
        let mut names = HashMap::<(usize, &str), usize>::new();
        for (row, record) in table.rows.iter().enumerate() {
            let invalid = DirectoryIssue::InvalidRow(row + 1);
            let entry = columns.decode(&record.cells).ok_or(invalid)?;
            let path = if entry.kind == EntryType::Directory {
                entry.path.strip_suffix('/').unwrap_or(entry.path)
            } else {
                entry.path
            };
            if path.len() > 4096 {
                return Err(invalid);
            }
            let mut parent = 0;
            let mut parts = path.split('/').enumerate().peekable();
            while let Some((depth, name)) = parts.next() {
                if depth >= MAX_DEPTH || !valid_leaf(name) {
                    return Err(invalid);
                }
                let last = parts.peek().is_none();
                let folder = !last || entry.kind == EntryType::Directory;
                if let Some(&id) = names.get(&(parent, name)) {
                    let prior = &mut nodes[id];
                    if folder != (prior.kind == EntryType::Directory)
                        || (folder && last && prior.row.is_some())
                    {
                        return Err(DirectoryIssue::Ambiguous(row + 1));
                    }
                    if folder {
                        if last {
                            prior.row = Some(row);
                        }
                        parent = id;
                        continue;
                    }
                }
                let id = nodes.len();
                if id > MAX_NODES {
                    return Err(DirectoryIssue::Limit);
                }
                nodes.push(Node {
                    name: name.to_owned(),
                    parent: Some(parent),
                    children: Vec::new(),
                    row: last.then_some(row),
                    kind: if folder {
                        EntryType::Directory
                    } else {
                        entry.kind
                    },
                    size: if folder { 0 } else { entry.size },
                    packed: if folder { empty } else { entry.packed },
                });
                nodes[parent].children.push(id);
                names.insert((parent, name), id);
                parent = id;
            }
            by_row.push(parent);
        }
        // 父节点先于子节点创建；逆序一次即可算出所有目录的总量，不重复计入显式目录行。
        for i in (1..nodes.len()).rev() {
            let (prior, rest) = nodes.split_at_mut(i);
            let node = &rest[0];
            let parent = &mut prior[node.parent.expect("non-root node")];
            parent.size = parent
                .size
                .checked_add(node.size)
                .ok_or(DirectoryIssue::Limit)?;
            if let (Some(total), Some(bytes)) = (&mut parent.packed, node.packed) {
                *total = total.checked_add(bytes).ok_or(DirectoryIssue::Limit)?;
            }
        }
        Ok(Self {
            index: Arc::new(Index {
                id: Uuid::new_v4(),
                layout: columns.layout(),
                nodes,
                by_row,
            }),
            id: 0,
        })
    }

    fn at(&self, id: usize) -> Self {
        Self {
            index: self.index.clone(),
            id,
        }
    }
    fn node(&self) -> &Node {
        &self.index.nodes[self.id]
    }
    pub fn root(&self) -> Self {
        self.at(0)
    }
    pub fn parent(&self) -> Option<Self> {
        self.node().parent.map(|id| self.at(id))
    }
    pub fn children(&self) -> impl ExactSizeIterator<Item = Self> + '_ {
        self.node().children.iter().map(|&id| self.at(id))
    }
    pub fn for_row(&self, row: usize) -> Option<Self> {
        self.index.by_row.get(row).map(|&id| self.at(id))
    }
    pub fn row(&self) -> Option<usize> {
        self.node().row
    }
    pub fn layout(&self) -> DirectoryLayout {
        self.index.layout
    }
    pub fn kind(&self) -> EntryType {
        self.node().kind
    }
    pub fn name(&self) -> &str {
        &self.node().name
    }
    pub fn size(&self) -> u64 {
        self.node().size
    }
    pub fn packed_size(&self) -> Option<u64> {
        self.node().packed
    }
    pub fn relative_path(&self) -> String {
        let mut path = Vec::new();
        let mut node = self.node();
        while let Some(parent) = node.parent {
            path.push(node.name.as_str());
            node = &self.index.nodes[parent];
        }
        path.reverse();
        path.join("/")
    }
}
