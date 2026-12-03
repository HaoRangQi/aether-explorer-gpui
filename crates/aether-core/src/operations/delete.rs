use super::{
    FileOperation, OperationPlan, execute::open_confirmed_parent, prepare_operation,
    staging::PrivateStage,
};
use crate::{
    AppError, AppErrorKind, CancelToken, ConflictStrategy, FileKind, Location, ObjectIdentity,
    OperationContext, Progress, Result, Store,
    fs::anchored::{AnchoredDir, after_rename, changed},
    platform::AtomicFs,
};
use std::{
    collections::HashMap,
    ffi::{OsStr, OsString},
    path::{Component, Path, PathBuf},
    sync::Arc,
};

type InodeKey = (u64, u64, FileKind);

fn inode_key(identity: &ObjectIdentity) -> InodeKey {
    (identity.device, identity.inode, identity.kind)
}

struct AliasObserver {
    parent: Arc<AnchoredDir>,
    name: OsString,
    path: PathBuf,
}

/// 只记录本批次 rename/unlink 产生的 inode 版本；下一别名仍须完整匹配。
#[derive(Default)]
pub(super) struct DeletionState {
    identities: HashMap<InodeKey, ObjectIdentity>,
    observers: HashMap<InodeKey, AliasObserver>,
}

impl DeletionState {
    pub(super) fn expected<'a>(&'a self, original: &'a ObjectIdentity) -> &'a ObjectIdentity {
        self.identities
            .get(&inode_key(original))
            .unwrap_or(original)
    }

    fn advance(
        &mut self,
        previous: &ObjectIdentity,
        current: ObjectIdentity,
        path: &Path,
    ) -> Result<()> {
        if !after_rename(&current, previous) {
            return Err(changed(path));
        }
        self.identities.insert(inode_key(&current), current);
        Ok(())
    }

    fn after_unlink(&mut self, previous: &ObjectIdentity, path: &Path) -> Result<()> {
        let key = inode_key(previous);
        let current = match self.observers.get(&key) {
            Some(observer) if observer.path != path => {
                Some(observer.parent.identity_at(&observer.name)?)
            }
            _ => None,
        };
        if let Some(current) = current {
            self.advance(previous, current, path)
        } else {
            self.identities.remove(&key);
            self.observers.remove(&key);
            Ok(())
        }
    }
}

/// 锚定每组已确认硬链接的最后一个名称，无须打开或读取叶子文件。
struct AliasCollector {
    last: HashMap<InodeKey, PathBuf>,
    parents: HashMap<PathBuf, Arc<AnchoredDir>>,
    observers: HashMap<InodeKey, AliasObserver>,
}

impl AliasCollector {
    fn new(plan: &OperationPlan) -> Self {
        fn collect(
            tree: &DeleteTree,
            path: &Path,
            aliases: &mut HashMap<InodeKey, (usize, PathBuf)>,
        ) {
            if tree.identity.kind != FileKind::Directory {
                let alias = aliases
                    .entry(inode_key(&tree.identity))
                    .or_insert_with(|| (0, path.to_owned()));
                alias.0 += 1;
                alias.1 = path.to_owned();
            }
            for (name, child) in &tree.children {
                collect(child, &path.join(name), aliases);
            }
        }
        let mut aliases = HashMap::new();
        for item in &plan.items {
            if let Some(path) = &item.source
                && let Some(tree) = plan.deletion_trees.get(path)
            {
                collect(tree, path, &mut aliases);
            }
        }
        Self {
            last: aliases
                .into_iter()
                .filter_map(|(key, (count, path))| (count > 1).then_some((key, path)))
                .collect(),
            parents: HashMap::new(),
            observers: HashMap::new(),
        }
    }

    fn record(
        &mut self,
        parent: &AnchoredDir,
        name: &OsStr,
        path: &Path,
        identity: &ObjectIdentity,
    ) -> Result<()> {
        let key = inode_key(identity);
        if self.last.get(&key).is_none_or(|last| last != path) {
            return Ok(());
        }
        let parent_path = path.parent().ok_or_else(|| changed(path))?;
        let parent = if let Some(parent) = self.parents.get(parent_path) {
            parent.clone()
        } else {
            let parent = Arc::new(AnchoredDir(
                parent
                    .0
                    .try_clone()
                    .map_err(|error| AppError::from_io(&error, parent_path))?,
            ));
            self.parents.insert(parent_path.to_owned(), parent.clone());
            parent
        };
        self.observers.insert(
            key,
            AliasObserver {
                parent,
                name: name.to_owned(),
                path: path.to_owned(),
            },
        );
        Ok(())
    }
}

struct RecoveryItem {
    path: PathBuf,
    detail: String,
}

struct DeleteFailure {
    error: Box<AppError>,
    retained: Vec<RecoveryItem>,
}

impl From<AppError> for DeleteFailure {
    fn from(error: AppError) -> Self {
        Self {
            error: Box::new(error),
            retained: Vec::new(),
        }
    }
}

impl DeleteFailure {
    fn rebase(&mut self, before: &Path, after: &Path) {
        for item in &mut self.retained {
            if let Ok(relative) = item.path.strip_prefix(before) {
                item.path = after.join(relative);
            }
        }
    }

    fn into_error(mut self) -> AppError {
        for item in self.retained {
            self.error.detail.push_str(&format!(
                "; recovery item retained at {}: {}",
                item.path.display(),
                item.detail
            ));
        }
        *self.error
    }
}

type DeleteResult<T> = std::result::Result<T, DeleteFailure>;

#[derive(Clone, Debug)]
pub(crate) struct DeleteTree {
    identity: ObjectIdentity,
    children: Vec<(OsString, DeleteTree)>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DeletionSummary {
    pub items: usize,
    pub bytes: u64,
}

impl OperationPlan {
    pub fn deletion_summary(&self) -> Option<DeletionSummary> {
        matches!(self.operation, FileOperation::Delete { .. }).then(|| {
            let mut summary = DeletionSummary::default();
            for tree in self.deletion_trees.values() {
                tree.count(&mut summary);
            }
            summary
        })
    }
}

impl DeleteTree {
    fn count(&self, summary: &mut DeletionSummary) {
        summary.items += 1;
        if self.identity.kind == FileKind::File {
            summary.bytes = summary.bytes.saturating_add(self.identity.size_bytes);
        }
        for (_, child) in &self.children {
            child.count(summary);
        }
    }
}

/// 冻结所选对象及所有后代；确认窗口必须展示这一份计划，执行前再次核验。
pub fn prepare_permanent_delete(
    sources: &[(PathBuf, ObjectIdentity)],
    cancel: &CancelToken,
) -> Result<OperationPlan> {
    cancel.check()?;
    for (path, _) in sources {
        if !path.is_absolute()
            || path.file_name().is_none()
            || path
                .components()
                .any(|part| !matches!(part, Component::RootDir | Component::Normal(_)))
        {
            return Err(AppError::new(
                AppErrorKind::InvalidPath,
                "Cannot delete a root or ambiguous path",
            )
            .at(path));
        }
        if sources.iter().any(|(other, identity)| {
            other != path && identity.kind == FileKind::Directory && path.starts_with(other)
        }) {
            return Err(AppError::new(
                AppErrorKind::InvalidPath,
                "Select the parent folder without also selecting its descendants",
            )
            .at(path));
        }
    }
    // 复用已验证的来源和父目录快照，只在完整清点成功后生成 Delete 计划。
    let paths = sources
        .iter()
        .map(|(path, _)| path.clone())
        .collect::<Vec<_>>();
    let mut plan = prepare_operation(
        FileOperation::Trash {
            sources: paths.clone(),
        },
        ConflictStrategy::Abort,
    )?;
    let mut count = 0;
    for (path, expected) in sources {
        plan.validate_source_identity(path, expected)?;
        let parent = AnchoredDir::open(path.parent().expect("validated parent"))?;
        plan.validate_parent_identity(path.parent().unwrap(), &parent.identity()?)?;
        let tree = capture_tree(
            &parent,
            path.file_name().unwrap(),
            path,
            parent.identity()?.device,
            cancel,
            &mut count,
            0,
        )?;
        if tree.identity != *expected {
            return Err(changed(path));
        }
        plan.deletion_trees.insert(path.clone(), tree);
    }
    plan.operation = FileOperation::Delete { sources: paths };
    plan.requires_large_batch_confirmation = count > 5000;
    Ok(plan)
}

fn capture_tree(
    parent: &AnchoredDir,
    name: &OsStr,
    path: &Path,
    device: u64,
    cancel: &CancelToken,
    count: &mut usize,
    depth: usize,
) -> Result<DeleteTree> {
    cancel.check()?;
    *count += 1;
    if *count > 100_000 || depth > 128 {
        return Err(AppError::new(
            AppErrorKind::ResourceLimit,
            "Deletion inventory exceeds 100,000 items or 128 levels; select a smaller group",
        )
        .at(path));
    }
    let identity = parent.identity_at(name)?;
    if identity.device != device {
        return Err(AppError::new(
            AppErrorKind::Unsupported,
            "Cannot delete a mounted volume or cross a mount boundary",
        )
        .at(path));
    }
    let mut children = Vec::new();
    match identity.kind {
        FileKind::Directory => {
            let directory = parent.child(name)?;
            if directory.identity()? != identity {
                return Err(changed(path));
            }
            let mut names = directory.entries()?;
            names.sort();
            for child in names {
                let tree = capture_tree(
                    &directory,
                    &child,
                    &path.join(&child),
                    device,
                    cancel,
                    count,
                    depth + 1,
                )?;
                children.push((child, tree));
            }
            if directory.identity()? != identity {
                return Err(changed(path));
            }
        }
        FileKind::File | FileKind::Symlink => {}
        _ => {
            return Err(AppError::new(
                AppErrorKind::Unsupported,
                "Devices, sockets and FIFOs cannot be permanently deleted here",
            )
            .at(path));
        }
    }
    if parent.identity_at(name)? != identity {
        return Err(changed(path));
    }
    Ok(DeleteTree { identity, children })
}

struct TreeVerifier<'a> {
    cancel: &'a CancelToken,
    state: &'a DeletionState,
    aliases: Option<&'a mut AliasCollector>,
}

impl TreeVerifier<'_> {
    fn verify(
        &mut self,
        parent: &AnchoredDir,
        name: &OsStr,
        path: &Path,
        tree: &DeleteTree,
        moved: bool,
    ) -> Result<()> {
        self.cancel.check()?;
        let current = parent.identity_at(name)?;
        let expected = self.state.expected(&tree.identity);
        if if moved {
            !after_rename(&current, expected)
        } else {
            current != *expected
        } {
            return Err(changed(path));
        }
        if tree.identity.kind == FileKind::Directory {
            let directory = parent.child(name)?;
            if directory.identity()? != current {
                return Err(changed(path));
            }
            let mut names = directory.entries()?;
            names.sort();
            if names.iter().ne(tree.children.iter().map(|(name, _)| name)) {
                return Err(changed(path));
            }
            for (name, child) in &tree.children {
                self.verify(&directory, name, &path.join(name), child, false)?;
            }
            if directory.identity()? != current {
                return Err(changed(path));
            }
        }
        if let Some(aliases) = self.aliases.as_deref_mut() {
            aliases.record(parent, name, path, &tree.identity)?;
        }
        Ok(())
    }
}

pub(super) fn validate_plan<A: AtomicFs>(
    plan: &OperationPlan,
    atomic: &A,
    context: &OperationContext,
) -> Result<DeletionState> {
    let state = DeletionState::default();
    let mut aliases = AliasCollector::new(plan);
    let mut verifier = TreeVerifier {
        cancel: &context.cancel,
        state: &state,
        aliases: Some(&mut aliases),
    };
    for item in &plan.items {
        let path = item
            .source
            .as_ref()
            .ok_or_else(|| AppError::internal("Missing deletion source"))?;
        let tree = plan
            .deletion_trees
            .get(path)
            .ok_or_else(|| AppError::internal("Missing confirmed deletion inventory"))?;
        let parent =
            open_confirmed_parent(plan, atomic, path.parent().ok_or_else(|| changed(path))?)?;
        verifier.verify(
            &AnchoredDir(atomic.clone_dir_file(&parent)?),
            path.file_name().unwrap(),
            path,
            tree,
            false,
        )?;
    }
    Ok(DeletionState {
        observers: aliases.observers,
        ..state
    })
}

pub(super) fn delete_verified<A: AtomicFs>(
    plan: &OperationPlan,
    path: &Path,
    parent: &A::Dir,
    atomic: &A,
    context: &OperationContext,
    store: Option<&Store>,
    state: &mut DeletionState,
) -> Result<()> {
    let tree = plan
        .deletion_trees
        .get(path)
        .ok_or_else(|| AppError::internal("Missing confirmed deletion inventory"))?;
    let mut removed = DeletionSummary::default();
    let result = remove_tree(
        parent,
        path.file_name().unwrap(),
        path,
        tree,
        atomic,
        context,
        &mut removed,
        Some((plan.id.as_str(), store)),
        state,
    );
    result.map_err(|failure| {
        let mut error = failure.into_error();
        if removed.items > 0 {
            error = error.with_code("PartiallyDeleted");
            error.detail = format!(
                "{} items were permanently deleted; remaining items were retained. {}",
                removed.items, error.detail
            );
        }
        error
    })
}

#[allow(clippy::too_many_arguments)]
fn remove_tree<A: AtomicFs>(
    parent: &A::Dir,
    name: &OsStr,
    path: &Path,
    tree: &DeleteTree,
    atomic: &A,
    context: &OperationContext,
    removed: &mut DeletionSummary,
    journal: Option<(&str, Option<&Store>)>,
    state: &mut DeletionState,
) -> DeleteResult<()> {
    context.cancel.check()?;
    let stage = PrivateStage::new(atomic, parent)?;
    if let Some((id, Some(store))) = journal {
        store.update_active_operation(id, "deleting", &serde_json::json!({"source": Location::Local(path.to_owned()), "staged_path": Location::Local(stage.path.join("item"))}))?;
    }
    let staged_name = OsStr::new("item");
    let mut captured = false;
    let result: DeleteResult<()> = (|| {
        let expected = state.expected(&tree.identity).clone();
        if atomic.identity_at(parent, name)? != expected {
            return Err(changed(path).into());
        }
        atomic.rename_no_replace(parent, name, &stage.dir, staged_name)?;
        captured = true;
        let moved = stage.anchor.identity_at(staged_name)?;
        if !after_rename(&moved, &expected) {
            return Err(changed(path).into());
        }
        if tree.identity.kind != FileKind::Directory {
            state.advance(&expected, moved.clone(), path)?;
        }
        TreeVerifier {
            cancel: &context.cancel,
            state,
            aliases: None,
        }
        .verify(&stage.anchor, staged_name, path, tree, true)?;
        if tree.identity.kind == FileKind::Directory {
            let directory = atomic.open_child_no_follow(&stage.dir, staged_name)?;
            if AnchoredDir(atomic.clone_dir_file(&directory)?).identity()? != moved {
                return Err(changed(path).into());
            }
            for (child, child_tree) in &tree.children {
                remove_tree(
                    &directory,
                    child,
                    &path.join(child),
                    child_tree,
                    atomic,
                    context,
                    removed,
                    None,
                    state,
                )?;
            }
        }
        context.cancel.check()?;
        let current = stage.anchor.identity_at(staged_name)?;
        if !current.same_object(&moved)
            || tree.identity.kind != FileKind::Directory && current != moved
        {
            return Err(changed(path).into());
        }
        // 目录仅用 rmdir 删除；新增或未确认的子项会阻止删除，并保留供恢复。
        stage.remove(staged_name, &current)?;
        captured = false;
        removed.items += 1;
        if tree.identity.kind == FileKind::File {
            removed.bytes = removed.bytes.saturating_add(tree.identity.size_bytes);
        }
        if tree.identity.kind != FileKind::Directory {
            state.after_unlink(&moved, path)?;
        }
        context.report(Progress {
            items_completed: removed.items,
            bytes_completed: removed.bytes,
            phase: "Deleting".into(),
            ..Default::default()
        });
        Ok(())
    })();
    if let Err(mut failure) = result {
        if captured {
            restore_failure(&stage, parent, name, atomic, &mut failure);
        }
        return Err(failure);
    }
    Ok(())
}

fn restore_failure<A: AtomicFs>(
    stage: &PrivateStage<'_, A>,
    parent: &A::Dir,
    name: &OsStr,
    atomic: &A,
    failure: &mut DeleteFailure,
) {
    let staged = stage.path.join("item");
    let destination = atomic
        .directory_path(parent)
        .map(|directory| directory.join(name));
    match atomic.rename_no_replace(&stage.dir, OsStr::new("item"), parent, name) {
        Ok(()) => match destination {
            Ok(destination) => failure.rebase(&staged, &destination),
            Err(error) => failure.error.detail.push_str(&format!(
                "; restored parent location could not be resolved: {}",
                error.detail
            )),
        },
        Err(error) => failure.retained.push(RecoveryItem {
            path: staged,
            detail: error.detail,
        }),
    }
}
