//! 只读扫描得到不可变的审阅清单。执行前把所选项重新绑定到常规文件操作计划。
use crate::{
    AppError, AppErrorKind, CancelToken, ConflictStrategy, FileEntry, FileKind, ObjectIdentity,
    Result,
    fs::anchored::{AnchoredDir, Source, changed},
    operations::{FileOperation, OperationPlan, prepare_operation, prepare_transfer},
};
use std::{
    cmp::Ordering,
    collections::{BTreeMap, BTreeSet, HashMap, HashSet},
    io::Read,
    path::{Path, PathBuf},
    sync::Arc,
};
mod compare;
mod duplicates;
pub use compare::compare;
pub use duplicates::duplicates;

const MAX_NODES: usize = 250_000;
const MAX_ROWS: usize = 5000;
const MAX_DEPTH: usize = 64;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Difference {
    Match,
    Missing,
    Changed,
    TargetOnly,
    Blocked,
    Duplicate,
}

#[derive(Debug)]
pub struct Row {
    pub path: PathBuf,
    pub kind: Difference,
    counterpart: Option<PathBuf>,
    keeper: Option<Arc<Node>>,
    /// 文件本身或已完整盘点的新增目录的数据字节数；不代表实际可释放的磁盘空间。
    pub bytes: u64,
    pub enclosed: usize,
    identity: ObjectIdentity,
    parent: ObjectIdentity,
    other: Option<ObjectIdentity>,
    destination_parent: Option<ObjectIdentity>,
    guards: Vec<(PathBuf, ObjectIdentity)>,
}

impl Row {
    /// 比较时是另一侧的对应位置，重复项时是要保留的原件。
    pub fn counterpart(&self) -> Option<&Path> {
        self.keeper
            .as_ref()
            .map(|node| node.path.as_path())
            .or(self.counterpart.as_deref())
    }
    pub fn is_directory(&self) -> bool {
        self.identity.kind == FileKind::Directory
    }
    pub fn selectable(&self) -> bool {
        matches!(
            self.kind,
            Difference::Missing | Difference::Changed | Difference::Duplicate
        )
    }
}

#[derive(Debug, Default)]
pub struct Report {
    rows: Vec<Row>,
    roots: Vec<PathBuf>,
    target: Option<PathBuf>,
    pub scanned: usize,
    pub skipped: usize,
    pub identical: usize,
    pub limited: bool,
}

impl Report {
    pub fn rows(&self) -> &[Row] {
        &self.rows
    }
    /// 已在扫描线程解析的实际根目录，供界面显示相对路径。
    pub fn roots(&self) -> &[PathBuf] {
        &self.roots
    }
    /// 整组只交换保留件，不增删行。调用方需撤销该行的勾选，因为它现在代表旧保留件。
    pub fn keep_duplicate(&mut self, index: usize) -> Result<()> {
        let row = self
            .rows
            .get_mut(index)
            .ok_or_else(|| invalid("Invalid result"))?;
        let old = row
            .keeper
            .clone()
            .ok_or_else(|| invalid("Not a duplicate"))?;
        let keep = Arc::new(Node {
            path: std::mem::replace(&mut row.path, old.path.clone()),
            parent: std::mem::replace(&mut row.parent, old.parent.clone()),
            identity: std::mem::replace(&mut row.identity, old.identity.clone()),
        });
        for row in &mut self.rows {
            if row
                .keeper
                .as_ref()
                .is_some_and(|node| Arc::ptr_eq(node, &old))
            {
                row.keeper = Some(keep.clone());
            }
        }
        Ok(())
    }
    fn push(&mut self, row: Row) {
        if self.rows.len() < MAX_ROWS {
            self.rows.push(row);
        } else {
            self.limited = true;
        }
    }
    fn visit(&mut self, cancel: &CancelToken) -> Result<bool> {
        cancel.check()?;
        if self.scanned >= MAX_NODES {
            self.limited = true;
        }
        if !self.limited {
            self.scanned += 1;
        }
        Ok(!self.limited)
    }
    /// 只接受这次扫描生成的行号。预检失败不提交部分批次。
    pub fn prepare(
        &self,
        selected: &BTreeSet<usize>,
        cancel: &CancelToken,
    ) -> Result<OperationPlan> {
        if selected.is_empty() {
            return Err(invalid("Select at least one result"));
        }
        let mut rows = Vec::new();
        for &i in selected {
            cancel.check()?;
            let row = self
                .rows
                .get(i)
                .filter(|r| r.selectable())
                .ok_or_else(|| invalid("Invalid selection"))?;
            if ObjectIdentity::read(&row.path)? != row.identity {
                return Err(changed(&row.path));
            }
            if let Some(keep) = &row.keeper
                && ObjectIdentity::read(&keep.path)? != keep.identity
            {
                return Err(changed(&keep.path));
            }
            for (path, expected) in &row.guards {
                cancel.check()?;
                if ObjectIdentity::read(path)? != *expected {
                    return Err(changed(path));
                }
            }
            rows.push(row);
        }
        let mut plan = if let Some(root) = &self.target {
            let mut batches = BTreeMap::<PathBuf, Vec<_>>::new();
            let replace = rows.iter().any(|r| r.kind == Difference::Changed);
            let strategy = if replace {
                ConflictStrategy::Replace
            } else {
                ConflictStrategy::Abort
            };
            for row in &rows {
                let dir = row
                    .counterpart
                    .as_deref()
                    .and_then(Path::parent)
                    .ok_or_else(|| invalid("Missing destination"))?;
                batches
                    .entry(dir.to_owned())
                    .or_default()
                    .push((row.path.clone(), row.identity.clone()));
            }
            let groups = batches
                .into_iter()
                .map(|(dir, sources)| {
                    cancel.check()?;
                    prepare_transfer(&sources, dir, false, strategy)
                })
                .collect::<Result<Vec<_>>>()?;
            OperationPlan::combine_copies(root, groups)?
        } else {
            prepare_operation(
                FileOperation::Trash {
                    sources: rows.iter().map(|r| r.path.clone()).collect(),
                },
                ConflictStrategy::Abort,
            )?
        };
        let by_source: HashMap<_, _> = plan
            .items()
            .iter()
            .filter_map(|i| i.source.as_ref().map(|p| (p, i)))
            .collect();
        if by_source.len() != rows.len() {
            return Err(invalid("Repeated source"));
        }
        let mut guards = HashMap::new();
        for row in rows {
            let item = by_source.get(&row.path).ok_or_else(|| changed(&row.path))?;
            if item.source_identity.as_ref() != Some(&row.identity) {
                return Err(changed(&row.path));
            }
            plan.validate_parent_identity(
                row.path.parent().ok_or_else(|| invalid("Missing parent"))?,
                &row.parent,
            )?;
            if let Some(expected) = &row.destination_parent {
                let target = row
                    .counterpart
                    .as_deref()
                    .ok_or_else(|| invalid("Missing destination"))?;
                if item.destination.as_deref() != Some(target)
                    || item.destination_identity != row.other
                {
                    return Err(changed(target));
                }
                plan.verify_target_directory(
                    target.parent().ok_or_else(|| invalid("Missing parent"))?,
                    expected,
                )?;
            }
            if let Some(keep) = &row.keeper {
                guards.insert(
                    row.path.clone(),
                    vec![(keep.path.clone(), keep.identity.clone())],
                );
            } else if !row.guards.is_empty() {
                guards.insert(row.path.clone(), row.guards.clone());
            }
        }
        plan.prerequisites = guards;
        Ok(plan)
    }
}

fn invalid(message: &'static str) -> AppError {
    AppError::new(AppErrorKind::InvalidPath, message)
}

#[derive(Clone, Debug)]
struct Node {
    path: PathBuf,
    identity: ObjectIdentity,
    parent: ObjectIdentity,
}
impl Node {
    fn row(&self, kind: Difference) -> Row {
        Row {
            path: self.path.clone(),
            kind,
            bytes: if self.identity.kind == FileKind::File {
                self.identity.size_bytes
            } else {
                0
            },
            enclosed: 0,
            identity: self.identity.clone(),
            parent: self.parent.clone(),
            counterpart: None,
            keeper: None,
            other: None,
            destination_parent: None,
            guards: Vec::new(),
        }
    }
    fn open(&self) -> Result<Source> {
        let source = Source::open(&self.path, Some(&self.identity))?;
        if source.identity.kind != FileKind::File {
            return Err(changed(&self.path));
        }
        Ok(source)
    }
}

fn compare_bytes(left: &Node, right: &Node, cancel: &CancelToken) -> Result<Ordering> {
    if left.identity.size_bytes != right.identity.size_bytes {
        return Ok(left.identity.size_bytes.cmp(&right.identity.size_bytes));
    }
    if left.identity.same_object(&right.identity) {
        return Ok(Ordering::Equal);
    }
    let (mut a, mut b) = (left.open()?, right.open()?);
    let (mut x, mut y) = (vec![0; 64 * 1024], vec![0; 64 * 1024]);
    let mut remaining = left.identity.size_bytes;
    let mut order = Ordering::Equal;
    while remaining > 0 {
        cancel.check()?;
        let n = remaining.min(x.len() as u64) as usize;
        read_chunk(&mut a, &mut x[..n])?;
        read_chunk(&mut b, &mut y[..n])?;
        order = x[..n].cmp(&y[..n]);
        if order != Ordering::Equal {
            break;
        }
        remaining -= n as u64;
    }
    a.check()?;
    b.check()?;
    Ok(order)
}
fn read_chunk(source: &mut Source, bytes: &mut [u8]) -> Result<()> {
    source
        .file
        .as_mut()
        .ok_or_else(|| changed(&source.path))?
        .read_exact(bytes)
        .map_err(|e| AppError::from_io(&e, &source.path))
}

fn root(path: &Path) -> Result<(PathBuf, AnchoredDir)> {
    if !path.is_absolute() {
        return Err(invalid("Choose an absolute local folder"));
    }
    let path = std::fs::canonicalize(path).map_err(|e| AppError::from_io(&e, path))?;
    let dir = AnchoredDir::open(&path)?;
    Ok((path, dir))
}

// 每次只打开一个层级。以目录对象去重，跳过链接、挂载边界和不可读子树。
fn walk(
    paths: &[PathBuf],
    hidden: bool,
    cancel: &CancelToken,
    mut visit: impl FnMut(Node, &mut Report) -> Result<()>,
) -> Result<Report> {
    if paths.is_empty() {
        return Err(invalid("Choose at least one local folder"));
    }
    let mut report = Report::default();
    let mut seen = HashSet::new();
    for path in paths {
        cancel.check()?;
        let (path, dir) = root(path)?;
        report.roots.push(path.clone());
        let mut pending = vec![(path, dir.identity()?, 0)];
        while let Some((path, id, depth)) = pending.pop() {
            cancel.check()?;
            if !seen.insert((id.device, id.inode)) {
                continue;
            }
            let opened = AnchoredDir::open(&path).and_then(|d| {
                if !d.identity()?.same_object(&id) {
                    return Err(changed(&path));
                }
                let names = d.entries()?;
                Ok((d, names))
            });
            let (dir, mut names) = match opened {
                Ok(t) => t,
                Err(e) if depth == 0 => return Err(e),
                Err(_) => {
                    report.skipped += 1;
                    continue;
                }
            };
            names.sort_unstable();
            for name in names {
                if !report.visit(cancel)? {
                    return Ok(report);
                }
                if !hidden && name.as_encoded_bytes().first() == Some(&b'.') {
                    continue;
                }
                let Ok(identity) = dir.identity_at(&name) else {
                    report.skipped += 1;
                    continue;
                };
                let child = path.join(name);
                match identity.kind {
                    FileKind::Directory if identity.device == id.device && depth < MAX_DEPTH => {
                        pending.push((child, identity, depth + 1))
                    }
                    FileKind::File if identity.device == id.device => visit(
                        Node {
                            path: child,
                            identity,
                            parent: id.clone(),
                        },
                        &mut report,
                    )?,
                    _ => report.skipped += 1,
                }
            }
        }
    }
    Ok(report)
}

pub fn search(
    paths: &[PathBuf],
    hidden: bool,
    cancel: &CancelToken,
    mut matches: impl FnMut(&FileEntry) -> bool,
) -> Result<Report> {
    walk(paths, hidden, cancel, |node, report| {
        match FileEntry::from_path(&node.path) {
            Ok(file) if file.identity.as_ref() == Some(&node.identity) => {
                if matches(&file) {
                    report.push(node.row(Difference::Match));
                }
            }
            _ => report.skipped += 1,
        }
        Ok(())
    })
}
