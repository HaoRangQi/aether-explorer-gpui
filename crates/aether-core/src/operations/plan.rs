use crate::{
    ActionKind, AppError, AppErrorKind, ConflictStrategy, ObjectIdentity, Result,
    validate_child_name,
};
use std::{
    collections::{HashMap, HashSet},
    ffi::OsString,
    path::{Path, PathBuf},
};

#[derive(Clone, Debug)]
pub enum FileOperation {
    Copy {
        sources: Vec<PathBuf>,
        target_dir: PathBuf,
    },
    Move {
        sources: Vec<PathBuf>,
        target_dir: PathBuf,
    },
    Rename {
        source: PathBuf,
        new_name: OsString,
    },
    CreateFile {
        parent: PathBuf,
        name: OsString,
        contents: Vec<u8>,
    },
    CreateDirectory {
        parent: PathBuf,
        name: OsString,
    },
    Trash {
        sources: Vec<PathBuf>,
    },
    Delete {
        sources: Vec<PathBuf>,
    },
    Compress {
        sources: Vec<PathBuf>,
        output: PathBuf,
    },
    Extract {
        archive: PathBuf,
        output_dir: PathBuf,
    },
}
#[derive(Clone, Debug)]
pub struct PlanItem {
    pub source: Option<PathBuf>,
    pub destination: Option<PathBuf>,
    pub source_identity: Option<ObjectIdentity>,
    pub destination_identity: Option<ObjectIdentity>,
}
#[derive(Clone, Debug)]
pub struct OperationPlan {
    pub id: String,
    pub revision: u64,
    pub requires_large_batch_confirmation: bool,
    pub(crate) operation: FileOperation,
    pub(crate) conflict: ConflictStrategy,
    pub(crate) items: Vec<PlanItem>,
    pub(crate) compression_sources: HashMap<PathBuf, ObjectIdentity>,
    pub(crate) extraction_destinations: HashMap<PathBuf, Option<ObjectIdentity>>,
    pub(crate) deletion_trees: HashMap<PathBuf, super::delete::DeleteTree>,
    parent_identities: HashMap<PathBuf, ObjectIdentity>,
    // 目录对比中的子项、重复治理中的保留件，执行前仍须是预览过的对象。
    pub(crate) prerequisites: HashMap<PathBuf, Vec<(PathBuf, ObjectIdentity)>>,
}
#[derive(Clone, Debug)]
pub struct ConfirmedPlan {
    pub(crate) plan: OperationPlan,
}
impl OperationPlan {
    pub fn items(&self) -> &[PlanItem] {
        &self.items
    }
    pub fn operation(&self) -> &FileOperation {
        &self.operation
    }
    pub fn conflict_strategy(&self) -> ConflictStrategy {
        self.conflict
    }

    /// 合并按目标父目录独立预检的单向复制。执行、历史与撤销始终采用每项的实际路径。
    pub(crate) fn combine_copies(root: &Path, groups: Vec<Self>) -> Result<Self> {
        let mut groups = groups.into_iter();
        let mut plan = groups
            .next()
            .ok_or_else(|| invalid("Select files to copy"))?;
        let FileOperation::Copy {
            sources,
            target_dir,
        } = &mut plan.operation
        else {
            return Err(invalid("Expected copy plan"));
        };
        if !target_dir.starts_with(root) {
            return Err(invalid("Unexpected copy destination"));
        }
        *target_dir = root.to_owned();
        for group in groups {
            let FileOperation::Copy {
                sources: more,
                target_dir: folder,
            } = group.operation
            else {
                return Err(invalid("Expected copy plan"));
            };
            if !folder.starts_with(root) || plan.conflict != group.conflict {
                return Err(invalid("Inconsistent copy plan"));
            }
            for (path, identity) in group.parent_identities {
                if plan
                    .parent_identities
                    .insert(path, identity.clone())
                    .is_some_and(|old| !old.same_object(&identity))
                {
                    return Err(AppError::new(
                        AppErrorKind::SourceChanged,
                        "Parent changed during preflight",
                    ));
                }
            }
            sources.extend(more);
            plan.items.extend(group.items);
        }
        plan.requires_large_batch_confirmation = plan.items.len() > 5000;
        Ok(plan)
    }
    /// Bind preparation to the directory represented by the selected UI candidate.
    pub fn verify_target_directory(&self, path: &Path, expected: &ObjectIdentity) -> Result<()> {
        self.validate_parent_identity(path, expected)
    }
    pub(crate) fn validate_source_identity(
        &self,
        path: &Path,
        expected: &ObjectIdentity,
    ) -> Result<()> {
        let captured = self
            .items
            .iter()
            .find(|item| item.source.as_deref() == Some(path))
            .and_then(|item| item.source_identity.as_ref())
            .or_else(|| self.compression_sources.get(path));
        if captured == Some(expected) {
            Ok(())
        } else {
            Err(AppError::new(
                AppErrorKind::SourceChanged,
                "Source changed since confirmation",
            )
            .at(path))
        }
    }
    pub(crate) fn validate_parent_identity(
        &self,
        path: &Path,
        expected: &ObjectIdentity,
    ) -> Result<()> {
        if self
            .parent_identities
            .get(path)
            .is_some_and(|captured| captured.same_object(expected))
        {
            Ok(())
        } else {
            Err(AppError::new(
                AppErrorKind::SourceChanged,
                "Parent directory changed since confirmation",
            )
            .at(path))
        }
    }
    /// Called only after the user approves this exact displayed plan, including a large-batch prompt.
    pub fn confirm(self) -> ConfirmedPlan {
        ConfirmedPlan { plan: self }
    }
}
impl ConfirmedPlan {
    pub fn id(&self) -> &str {
        &self.plan.id
    }
    pub fn plan(&self) -> &OperationPlan {
        &self.plan
    }
}
impl FileOperation {
    pub fn action(&self) -> ActionKind {
        match self {
            Self::Copy { .. } => ActionKind::Copy,
            Self::Move { .. } => ActionKind::Move,
            Self::Rename { .. } => ActionKind::Rename,
            Self::CreateFile { .. } => ActionKind::CreateFile,
            Self::CreateDirectory { .. } => ActionKind::CreateDirectory,
            Self::Trash { .. } => ActionKind::Trash,
            Self::Delete { .. } => ActionKind::Delete,
            Self::Compress { .. } => ActionKind::Compress,
            Self::Extract { .. } => ActionKind::Extract,
        }
    }
}
pub fn prepare_operation(
    mut operation: FileOperation,
    conflict: ConflictStrategy,
) -> Result<OperationPlan> {
    let mut items = Vec::new();
    let mut compression_sources = HashMap::new();
    let mut extraction_destinations = HashMap::new();
    match &mut operation {
        FileOperation::Delete { .. } => {
            return Err(invalid(
                "Permanent deletion requires prepare_permanent_delete and a confirmed inventory",
            ));
        }
        FileOperation::Copy {
            sources,
            target_dir,
        }
        | FileOperation::Move {
            sources,
            target_dir,
        } => {
            require_directory(target_dir)?;
            dedup(sources);
            for source in sources {
                let name = source
                    .file_name()
                    .ok_or_else(|| invalid("Cannot copy or move a filesystem root"))?;
                let identity = ObjectIdentity::read(source)?;
                if identity.kind == crate::FileKind::Directory
                    && target_dir
                        .canonicalize()
                        .map_err(|e| AppError::from_io(&e, target_dir))?
                        .starts_with(
                            source
                                .canonicalize()
                                .map_err(|e| AppError::from_io(&e, source))?,
                        )
                {
                    return Err(invalid("Destination is inside the source directory"));
                }
                items.push(item(Some(source.clone()), Some(target_dir.join(name)))?);
            }
        }
        FileOperation::Rename { source, new_name } => {
            validate_child_name(new_name)?;
            let parent = source
                .parent()
                .ok_or_else(|| invalid("Cannot rename filesystem root"))?;
            items.push(item(Some(source.clone()), Some(parent.join(new_name)))?);
        }
        FileOperation::CreateFile { parent, name, .. }
        | FileOperation::CreateDirectory { parent, name } => {
            require_directory(parent)?;
            validate_child_name(name)?;
            items.push(item(None, Some(parent.join(name)))?);
        }
        FileOperation::Trash { sources } => {
            dedup(sources);
            for source in sources {
                if source.parent().is_none() {
                    return Err(invalid("Cannot trash filesystem root"));
                }
                items.push(item(Some(source.clone()), None)?);
            }
        }
        FileOperation::Compress { sources, output } => {
            dedup(sources);
            if sources.is_empty() {
                return Err(invalid("No archive inputs selected"));
            }
            require_directory(
                output
                    .parent()
                    .ok_or_else(|| invalid("Archive output needs a directory"))?,
            )?;
            for source in sources.iter() {
                compression_sources.insert(source.clone(), ObjectIdentity::read(source)?);
                if source == output {
                    return Err(invalid("Archive cannot include its own output"));
                }
            }
            items.push(item(None, Some(output.clone()))?);
        }
        FileOperation::Extract {
            archive,
            output_dir,
        } => {
            require_directory(output_dir)?;
            items.push(item(Some(archive.clone()), Some(output_dir.clone()))?);
            for entry in crate::archive::list_zip(archive, Default::default())? {
                let name = PathBuf::from(entry.name.split('/').next().expect("validated entry"));
                let path = output_dir.join(&name);
                if let std::collections::hash_map::Entry::Vacant(entry) =
                    extraction_destinations.entry(name)
                {
                    let snapshot = item(None, Some(path.clone()))?;
                    entry.insert(snapshot.destination_identity);
                }
            }
        }
    }
    if items.is_empty() {
        return Err(invalid("No items selected"));
    }
    if conflict == ConflictStrategy::Abort && !matches!(operation, FileOperation::Extract { .. }) {
        for item in &items {
            if let Some(destination) = &item.destination {
                let same = item
                    .source
                    .as_ref()
                    .is_some_and(|source| source == destination);
                if item.destination_identity.is_some()
                    && !(same
                        && matches!(
                            operation,
                            FileOperation::Move { .. } | FileOperation::Rename { .. }
                        ))
                {
                    return Err(AppError::new(
                        AppErrorKind::Conflict,
                        "Destination already exists",
                    )
                    .with_code("operation.destination_exists")
                    .at(destination));
                }
            }
        }
    }
    let mut parent_identities = HashMap::new();
    for path in items
        .iter()
        .flat_map(|item| [item.source.as_ref(), item.destination.as_ref()])
        .flatten()
        .chain(compression_sources.keys())
    {
        if let Some(parent) = path.parent() {
            parent_identities.insert(parent.to_owned(), ObjectIdentity::read_follow(parent)?);
        }
    }
    if let FileOperation::Extract { output_dir, .. } = &operation {
        parent_identities.insert(output_dir.clone(), ObjectIdentity::read_follow(output_dir)?);
    }
    Ok(OperationPlan {
        id: uuid::Uuid::new_v4().to_string(),
        revision: 1,
        requires_large_batch_confirmation: items.len() > 5000,
        operation,
        conflict,
        items,
        compression_sources,
        extraction_destinations,
        deletion_trees: HashMap::new(),
        parent_identities,
        prerequisites: HashMap::new(),
    })
}
fn item(source: Option<PathBuf>, destination: Option<PathBuf>) -> Result<PlanItem> {
    let source_identity = source
        .as_ref()
        .map(|p| ObjectIdentity::read(p))
        .transpose()?;
    let destination_identity = destination
        .as_ref()
        .map(|p| match ObjectIdentity::read(p) {
            Ok(identity) => Ok(Some(identity)),
            Err(e) if e.kind == AppErrorKind::NotFound => Ok(None),
            Err(e) => Err(e),
        })
        .transpose()?
        .flatten();
    Ok(PlanItem {
        source,
        destination,
        source_identity,
        destination_identity,
    })
}
fn require_directory(path: &Path) -> Result<()> {
    let metadata = std::fs::metadata(path).map_err(|e| AppError::from_io(&e, path))?;
    if metadata.is_dir() {
        Ok(())
    } else {
        Err(invalid("Destination is not a directory").at(path))
    }
}
fn dedup(paths: &mut Vec<PathBuf>) {
    let mut seen = HashSet::new();
    paths.retain(|p| seen.insert(p.clone()));
}
fn invalid(detail: &str) -> AppError {
    AppError::new(AppErrorKind::InvalidPath, detail)
}
