//! 同名目录递归比较。仅源端存在的完整子树作为一项；无法完整检查时禁止整树复制。
use super::*;

struct Side {
    path: PathBuf,
    dir: AnchoredDir,
    id: ObjectIdentity,
}
impl Side {
    fn open(path: &Path) -> Result<Self> {
        let (path, dir) = root(path)?;
        Ok(Self {
            path,
            id: dir.identity()?,
            dir,
        })
    }
    fn child(&self, node: &Node) -> Result<Self> {
        let name = node
            .path
            .file_name()
            .ok_or_else(|| invalid("Missing name"))?;
        let dir = self.dir.child(name)?;
        if dir.identity()? != node.identity {
            return Err(changed(&node.path));
        }
        Ok(Self {
            path: node.path.clone(),
            dir,
            id: node.identity.clone(),
        })
    }
    fn node(&self, name: &std::ffi::OsStr) -> Result<Node> {
        Ok(Node {
            path: self.path.join(name),
            identity: self.dir.identity_at(name)?,
            parent: self.id.clone(),
        })
    }
    fn supports(&self, node: &Node) -> bool {
        matches!(node.identity.kind, FileKind::File | FileKind::Directory)
            && self.id.device == node.identity.device
    }
}

struct Comparison<'a> {
    hidden: bool,
    cancel: &'a CancelToken,
    report: Report,
}
impl Comparison<'_> {
    fn inventory(&mut self, side: &Side, row: &mut Row, depth: usize) -> Result<bool> {
        if depth > MAX_DEPTH {
            return Ok(false);
        }
        for name in side.dir.entries()? {
            if !self.report.visit(self.cancel)?
                || (!self.hidden && name.as_encoded_bytes().first() == Some(&b'.'))
            {
                return Ok(false);
            }
            let node = side.node(&name)?;
            if !side.supports(&node) {
                return Ok(false);
            }
            if node.identity.kind == FileKind::Directory {
                if !self.inventory(&side.child(&node)?, row, depth + 1)? {
                    return Ok(false);
                }
            } else {
                row.bytes = row.bytes.saturating_add(node.identity.size_bytes);
            }
            row.guards.push((node.path, node.identity));
        }
        if side.dir.identity()? != side.id {
            return Err(changed(&side.path));
        }
        Ok(true)
    }
    fn compare(&mut self, left: &Side, right: &Side, depth: usize) -> Result<()> {
        let mut names = left.dir.entries()?;
        names.sort_unstable();
        let mut other = right.dir.entries()?.into_iter().collect::<BTreeSet<_>>();
        for name in names {
            if !self.report.visit(self.cancel)? {
                return Ok(());
            }
            let present = other.remove(&name);
            if !self.hidden && name.as_encoded_bytes().first() == Some(&b'.') {
                continue;
            }
            let source = left.node(&name)?;
            let mut row = source.row(Difference::Blocked);
            row.counterpart = Some(right.path.join(&name));
            row.destination_parent = Some(right.id.clone());
            if left.supports(&source) && depth < MAX_DEPTH {
                if !present {
                    let complete = source.identity.kind != FileKind::Directory
                        || self.inventory(&left.child(&source)?, &mut row, depth + 1)?;
                    if complete {
                        row.kind = Difference::Missing;
                        row.enclosed = row.guards.len();
                    }
                } else {
                    let target = right.node(&name)?;
                    if right.supports(&target) && source.identity.kind == target.identity.kind {
                        if source.identity.kind == FileKind::Directory {
                            self.compare(&left.child(&source)?, &right.child(&target)?, depth + 1)?;
                            continue;
                        }
                        if compare_bytes(&source, &target, self.cancel)? == Ordering::Equal {
                            self.report.identical += 1;
                            continue;
                        }
                        row.kind = Difference::Changed;
                        row.other = Some(target.identity);
                    }
                }
            }
            if row.kind == Difference::Blocked {
                self.report.skipped += 1;
                row.guards.clear();
                row.bytes = 0;
            }
            self.report.push(row);
        }
        for name in other {
            if !self.report.visit(self.cancel)? {
                return Ok(());
            }
            if self.hidden || name.as_encoded_bytes().first() != Some(&b'.') {
                self.report
                    .push(right.node(&name)?.row(Difference::TargetOnly));
            }
        }
        if left.dir.identity()? != left.id {
            return Err(changed(&left.path));
        }
        if right.dir.identity()? != right.id {
            return Err(changed(&right.path));
        }
        Ok(())
    }
}

pub fn compare(from: &Path, to: &Path, hidden: bool, cancel: &CancelToken) -> Result<Report> {
    cancel.check()?;
    let left = Side::open(from)?;
    let right = Side::open(to)?;
    if left.id.same_object(&right.id)
        || left.path.starts_with(&right.path)
        || right.path.starts_with(&left.path)
    {
        return Err(
            invalid("Choose two separate folders, not a folder and its child")
                .with_code("folders.overlap"),
        );
    }
    let mut cmp = Comparison {
        hidden,
        cancel,
        report: Report {
            roots: vec![left.path.clone(), right.path.clone()],
            target: Some(right.path.clone()),
            ..Default::default()
        },
    };
    cmp.compare(&left, &right, 0)?;
    Ok(cmp.report)
}
