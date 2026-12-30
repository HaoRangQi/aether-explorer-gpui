use super::archive::ArchiveExecution;
use super::copy::{copy_object, operation_progress, write_owned};
use super::{ConfirmedPlan, FileOperation, OperationPlan, PlanItem, staging::PrivateStage};
use crate::fs::anchored::{AnchoredDir, Source, after_rename, changed};
use crate::{
    platform::{AtomicFs, TrashService},
    *,
};
use std::{
    ffi::{OsStr, OsString},
    path::{Path, PathBuf},
};

pub fn execute_operation<A: AtomicFs>(
    confirmed: &ConfirmedPlan,
    atomic: &A,
    trash: &dyn TrashService,
    context: &OperationContext,
) -> OperationResult {
    execute_inner(confirmed, atomic, trash, context, None, None)
}
pub fn execute_recorded_operation<A: AtomicFs>(
    store: &Store,
    confirmed: &ConfirmedPlan,
    atomic: &A,
    trash: &dyn TrashService,
    context: &OperationContext,
    source: &str,
    title: &str,
) -> Result<OperationResult> {
    execute_recorded_inner(
        store, confirmed, atomic, trash, context, source, title, None, None,
    )
}
#[allow(clippy::too_many_arguments)]
pub(crate) fn execute_recorded_inner<A: AtomicFs>(
    store: &Store,
    confirmed: &ConfirmedPlan,
    atomic: &A,
    trash: &dyn TrashService,
    context: &OperationContext,
    source: &str,
    title: &str,
    archive: Option<ArchiveExecution<'_>>,
    proposal: Option<history::PluginProvenance>,
) -> Result<OperationResult> {
    if !matches!(source, "manual" | "ai") {
        return Err(AppError::new(
            AppErrorKind::InvalidPath,
            "Operation source must be manual or ai",
        ));
    }
    let items:Vec<_>=confirmed.plan.items.iter().map(|item|serde_json::json!({"source":item.source.as_ref().map(|p|Location::Local(p.clone())),"destination":item.destination.as_ref().map(|p|Location::Local(p.clone())),"source_identity":item.source_identity,"destination_identity":item.destination_identity})).collect();
    store.begin_active_operation(
        confirmed.id(),
        &format!("{:?}", confirmed.plan.operation.action()),
        &serde_json::json!({"items":items}),
    )?;
    let mut result = execute_inner(confirmed, atomic, trash, context, Some(store), archive);
    let provenance = archive
        .filter(|_| matches!(confirmed.plan.operation, FileOperation::Compress { .. }))
        .and_then(|execution| execution.encoder.provenance())
        .or(proposal);
    if let Err(error) = store.append_history_with_provenance(&result, source, title, provenance) {
        result.warnings.push(error.with_code("HistorySaveFailed"));
    }
    Ok(result)
}
pub(super) fn execute_inner<A: AtomicFs>(
    confirmed: &ConfirmedPlan,
    atomic: &A,
    trash: &dyn TrashService,
    context: &OperationContext,
    store: Option<&Store>,
    archive: Option<ArchiveExecution<'_>>,
) -> OperationResult {
    let plan = &confirmed.plan;
    let archive_start = archive
        .filter(|_| matches!(plan.operation, FileOperation::Compress { .. }))
        .map(|execution| super::archive::ExecutionGuard::begin(execution.encoder, context))
        .transpose();
    let (_archive_guard, archive_error) = match archive_start {
        Ok(guard) => (guard, None),
        Err(error) => (None, Some(error)),
    };
    let mut effects = Vec::with_capacity(plan.items.len());
    let deletion_check = if let Some(error) = archive_error {
        Err(error)
    } else if matches!(plan.operation, FileOperation::Delete { .. }) {
        super::delete::validate_plan(plan, atomic, context)
    } else {
        Ok(super::delete::DeletionState::default())
    };
    let (mut deletion_state, mut journal_error) = match deletion_check {
        Ok(state) => (state, None),
        Err(error) => (super::delete::DeletionState::default(), Some(error)),
    };
    let mut warnings = Vec::new();
    let mut progress = operation_progress(plan);
    context.report(progress.clone());
    for (ordinal, item) in plan.items.iter().enumerate() {
        let mut effect = OperationEffect {
            operation_id: plan.id.clone(),
            item_id: ordinal.to_string(),
            action: plan.operation.action(),
            source: item.source.clone(),
            requested_destination: item.destination.clone(),
            actual_destination: None,
            source_before: item.source_identity.clone(),
            source_after: item.source_identity.clone(),
            destination_before: item.destination_identity.clone(),
            destination_after: None,
            source_parent_identity: None,
            destination_parent_identity: None,
            outcome: ItemOutcome::Failed,
            source_retained: item.source.is_some(),
            overwritten: false,
            error: None,
            undo: UndoEligibility::Unavailable("Operation has not committed".into()),
            undo_state: UndoState::Unavailable,
            outputs: Vec::new(),
            warnings: Vec::new(),
            undo_completed: Vec::new(),
            undo_pending: None,
        };
        let result = if let Some(error) = &journal_error {
            Err(error.clone())
        } else {
            context.cancel.check().and_then(|_| {
                execute_item(
                    plan,
                    item,
                    atomic,
                    trash,
                    context,
                    &mut effect,
                    store,
                    &mut deletion_state,
                    archive,
                    &mut progress,
                )
            })
        };
        if let Err(error) = result {
            effect.outcome = if error.kind == AppErrorKind::Cancelled {
                ItemOutcome::Cancelled
            } else {
                ItemOutcome::Failed
            };
            effect.error = Some(error);
        }
        if effect.outcome.succeeded()
            || effect.action == ActionKind::Extract && !effect.outputs.is_empty()
        {
            effect.undo = if effect.overwritten {
                UndoEligibility::Unavailable("The operation replaced an existing item".into())
            } else if effect.action == ActionKind::Delete {
                UndoEligibility::Unavailable("Permanently deleted items cannot be restored".into())
            } else if effect.action == ActionKind::Trash && effect.destination_after.is_none() {
                UndoEligibility::Unavailable(
                    "The trash service does not provide a verified restoration identifier".into(),
                )
            } else if effect.action == ActionKind::Extract && effect.outputs.is_empty() {
                UndoEligibility::Unavailable("The archive created no outputs".into())
            } else if effect.destination_after.is_none() {
                UndoEligibility::Unavailable("The committed object identity is unavailable".into())
            } else if effect.outputs.len() > 2000 {
                UndoEligibility::Unavailable("The output inventory exceeds 2000 items".into())
            } else {
                UndoEligibility::Available
            };
            effect.undo_state = if effect.undo == UndoEligibility::Available {
                UndoState::NotRequested
            } else {
                UndoState::Unavailable
            };
        }
        if let Some(source) = &effect.source {
            effect.source_after = ObjectIdentity::read(source).ok();
            effect.source_retained = effect.source_after.as_ref().is_some_and(|current| {
                effect
                    .source_before
                    .as_ref()
                    .is_some_and(|before| current.same_object(before))
            });
        }
        if effect.outcome.succeeded()
            && !matches!(
                plan.operation,
                FileOperation::Copy { .. }
                    | FileOperation::Move { .. }
                    | FileOperation::CreateFile { .. }
            )
        {
            progress.bytes_completed = progress.bytes_completed.saturating_add(
                effect
                    .outputs
                    .iter()
                    .filter(|o| o.identity.kind == FileKind::File)
                    .map(|o| o.identity.size_bytes)
                    .sum::<u64>(),
            );
        }
        progress.phase = if matches!(effect.outcome, ItemOutcome::Moved | ItemOutcome::Renamed) {
            "Moved"
        } else {
            "Committed"
        }
        .into();
        effects.push(effect);
        if let Some(store) = store
            && let Err(error) = store.update_active_operation(
                &plan.id,
                "running",
                &serde_json::json!({"effects":effects}),
            )
        {
            journal_error = Some(error.clone());
            warnings.push(error.with_code("OperationJournalFailed"));
        }
        progress.items_completed = effects.len();
        context.report(progress.clone());
    }
    let succeeded = effects
        .iter()
        .any(|e| e.outcome.succeeded() || e.action == ActionKind::Extract && !e.outputs.is_empty());
    let failed = effects.iter().any(|e| e.outcome == ItemOutcome::Failed);
    let cancelled = effects.iter().any(|e| e.outcome == ItemOutcome::Cancelled);
    let partially_deleted = effects.iter().any(|effect| {
        effect
            .error
            .as_ref()
            .is_some_and(|error| error.code == "PartiallyDeleted")
    });
    let state = if partially_deleted || failed && succeeded {
        TaskState::Partial
    } else if failed {
        TaskState::Failed
    } else if cancelled {
        if succeeded {
            TaskState::Partial
        } else {
            TaskState::Cancelled
        }
    } else {
        TaskState::Succeeded
    };
    OperationResult {
        operation_id: plan.id.clone(),
        state,
        effects,
        warnings,
    }
}

// The plan owns confirmation snapshots; every mutable namespace is opened and checked here.
#[allow(clippy::too_many_arguments)]
fn execute_item<A: AtomicFs>(
    plan: &OperationPlan,
    item: &PlanItem,
    atomic: &A,
    trash: &dyn TrashService,
    context: &OperationContext,
    effect: &mut OperationEffect,
    store: Option<&Store>,
    deletion_state: &mut super::delete::DeletionState,
    archive: Option<ArchiveExecution<'_>>,
    progress: &mut Progress,
) -> Result<()> {
    let operation = &plan.operation;
    if matches!(operation, FileOperation::Compress { .. }) && archive.is_none() {
        return Err(super::archive::provider_required());
    }
    let strategy = plan.conflict;
    let source_parent = item
        .source
        .as_ref()
        .map(|path| {
            let parent = path.parent().ok_or_else(|| changed(path))?;
            open_confirmed_parent(plan, atomic, parent)
        })
        .transpose()?;
    effect.source_parent_identity = source_parent
        .as_ref()
        .map(|parent| AnchoredDir(atomic.clone_dir_file(parent)?).identity())
        .transpose()?;
    if let (Some(parent), Some(source), Some(expected)) =
        (&source_parent, &item.source, &item.source_identity)
    {
        let expected = if matches!(operation, FileOperation::Delete { .. }) {
            deletion_state.expected(expected)
        } else {
            expected
        };
        if atomic.identity_at(parent, source.file_name().expect("source name"))? != *expected {
            return Err(changed(source));
        }
    }
    if let Some(source) = &item.source
        && let Some(guards) = plan.prerequisites.get(source)
    {
        for (path, expected) in guards {
            context.cancel.check()?;
            if ObjectIdentity::read(path)? != *expected {
                return Err(changed(path));
            }
        }
    }
    if matches!(operation, FileOperation::Trash { .. }) {
        let source = item.source.as_ref().expect("trash source");
        let receipt = super::staging::trash_verified(
            source_parent.as_ref().expect("source parent"),
            source.file_name().expect("source name"),
            item.source_identity.as_ref().expect("source identity"),
            false,
            atomic,
            trash,
        )?;
        effect.outcome = ItemOutcome::Trashed;
        effect.source_retained = false;
        if let Some(path) = receipt
            .restore_token
            .as_deref()
            .and_then(|token| url::Url::parse(token).ok())
            .and_then(|url| url.to_file_path().ok())
        {
            let verified = (|| -> Result<_> {
                let identity = ObjectIdentity::read(&path)?;
                if !after_rename(
                    &identity,
                    item.source_identity.as_ref().expect("trash identity"),
                ) {
                    return Err(changed(&path));
                }
                Ok(identity)
            })();
            match verified {
                Ok(identity) => {
                    effect.actual_destination = Some(path);
                    effect.destination_after = Some(identity);
                }
                Err(error) => effect.warnings.push(error),
            }
        }
        return Ok(());
    }
    if matches!(operation, FileOperation::Delete { .. }) {
        let source = item.source.as_ref().expect("delete source");
        super::delete::delete_verified(
            plan,
            source,
            source_parent.as_ref().expect("source parent"),
            atomic,
            context,
            store,
            deletion_state,
        )?;
        effect.outcome = ItemOutcome::Deleted;
        effect.source_retained = false;
        return Ok(());
    }
    if let FileOperation::Extract {
        archive,
        output_dir,
    } = operation
    {
        let source = Source::at(
            AnchoredDir(atomic.clone_dir_file(source_parent.as_ref().expect("archive parent"))?),
            archive.file_name().expect("archive name"),
            archive,
            item.source_identity.as_ref(),
        )?;
        let root = open_confirmed_parent(plan, atomic, output_dir)?;
        return super::extract::execute(plan, source, &root, atomic, trash, context, effect);
    }
    let requested = item.destination.as_ref().expect("destination");
    let target = open_confirmed_parent(
        plan,
        atomic,
        requested.parent().ok_or_else(|| changed(requested))?,
    )?;
    let target_path = atomic.directory_path(&target)?;
    effect.destination_parent_identity =
        Some(AnchoredDir(atomic.clone_dir_file(&target)?).identity()?);
    let name = requested.file_name().ok_or_else(|| changed(requested))?;
    let destination = target_path.join(name);
    if let (Some(source), Some(parent)) = (&item.source, &source_parent)
        && matches!(
            operation,
            FileOperation::Move { .. } | FileOperation::Rename { .. }
        )
        && source.file_name() == Some(name)
        && AnchoredDir(atomic.clone_dir_file(parent)?)
            .identity()?
            .same_object(&AnchoredDir(atomic.clone_dir_file(&target)?).identity()?)
    {
        effect.outcome = ItemOutcome::SkippedSameDirectory;
        effect.actual_destination = Some(source.clone());
        return Ok(());
    }
    if strategy == ConflictStrategy::Skip && existing(atomic, &target, name)?.is_some() {
        effect.outcome = ItemOutcome::SkippedConflict;
        return Ok(());
    }
    if strategy == ConflictStrategy::Replace {
        verify_replacement(atomic, &target, name, item.destination_identity.as_ref())?;
    }
    let mut source_identity = item.source_identity.clone();
    let mut destination_identity = item.destination_identity.clone();
    if matches!(
        operation,
        FileOperation::Move { .. } | FileOperation::Rename { .. }
    ) {
        let source = item.source.as_ref().expect("move source");
        let source_dir = source_parent.as_ref().expect("move parent");
        let source_name = source.file_name().expect("move source name");
        let stage = PrivateStage::new(atomic, &target)?;
        let moved = stage.capture(
            source_dir,
            source_name,
            source_identity.as_ref().expect("move identity"),
        );
        let result = moved.and_then(|identity| {
            commit(
                atomic,
                &stage.dir,
                OsStr::new("item"),
                &identity,
                &target,
                &destination,
                strategy,
                destination_identity.as_ref(),
                trash,
                context,
            )
        });
        match result {
            Ok(commit) => {
                effect.actual_destination = Some(commit.path);
                effect.destination_after = Some(commit.identity);
                effect.overwritten = commit.overwritten;
                effect.warnings.extend(commit.warnings);
                effect.outcome = if matches!(operation, FileOperation::Rename { .. }) {
                    ItemOutcome::Renamed
                } else {
                    ItemOutcome::Moved
                };
                effect.source_retained = false;
                return Ok(());
            }
            Err(mut error) => {
                let expected = source_identity.as_ref().expect("move identity");
                if stage
                    .anchor
                    .identity_at(OsStr::new("item"))
                    .is_ok_and(|item| item.same_object(expected))
                {
                    stage.restore(
                        OsStr::new("item"),
                        expected,
                        source_dir,
                        source_name,
                        &mut error,
                    );
                    let current = atomic.identity_at(source_dir, source_name)?;
                    if !after_rename(&current, expected) {
                        return Err(error);
                    }
                    source_identity = Some(current);
                }
                if error.code == "EXDEV" && matches!(operation, FileOperation::Move { .. }) {
                    let target_device = AnchoredDir(atomic.clone_dir_file(&target)?)
                        .identity()?
                        .device;
                    let source_is_cross_device = source_identity
                        .as_ref()
                        .is_some_and(|identity| identity.device != target_device);
                    progress.bytes_total = source_is_cross_device
                        .then(|| {
                            plan.items.iter().try_fold(0u64, |total, candidate| {
                                let identity = candidate.source_identity.as_ref()?;
                                match identity.kind {
                                    FileKind::File if identity.device != target_device => {
                                        total.checked_add(identity.size_bytes)
                                    }
                                    FileKind::File | FileKind::Symlink => Some(total),
                                    _ => None,
                                }
                            })
                        })
                        .flatten();
                    if let Some(expected) = &destination_identity {
                        let current = atomic.identity_at(&target, name)?;
                        if !after_rename(&current, expected) {
                            return Err(changed(&destination));
                        }
                        destination_identity = Some(current);
                    }
                } else if error.kind == AppErrorKind::Conflict && strategy == ConflictStrategy::Skip
                {
                    effect.outcome = ItemOutcome::SkippedConflict;
                    return Ok(());
                } else {
                    return Err(error);
                }
            }
        }
    }
    // Open selected sources before creating any staging directory or invoking output hooks.
    let mut source = match operation {
        FileOperation::Copy { .. } | FileOperation::Move { .. } => Some(Source::at(
            AnchoredDir(atomic.clone_dir_file(source_parent.as_ref().expect("copy parent"))?),
            item.source
                .as_ref()
                .expect("copy source")
                .file_name()
                .expect("copy name"),
            item.source.as_ref().expect("copy source"),
            source_identity.as_ref(),
        )?),
        _ => None,
    };
    let mut compression_sources = Vec::new();
    if let FileOperation::Compress { sources, .. } = operation {
        for path in sources {
            let parent =
                open_confirmed_parent(plan, atomic, path.parent().ok_or_else(|| changed(path))?)?;
            compression_sources.push(Source::at(
                AnchoredDir(atomic.clone_dir_file(&parent)?),
                path.file_name().ok_or_else(|| changed(path))?,
                path,
                plan.compression_sources.get(path),
            )?);
        }
    }
    let stage = PrivateStage::new(atomic, &target)?;
    let stage_name = OsStr::new("item");
    let stage_path = stage.path.join(stage_name);
    let target_identity = AnchoredDir(atomic.clone_dir_file(&target)?).identity()?;
    for source in &mut compression_sources {
        if source.identity.same_object(&target_identity) {
            source.refresh_directory()?;
        }
    }
    let mut outputs = Vec::new();
    let write_result = (|| {
        if let Some(store) = store {
            store.update_active_operation(&effect.operation_id, "staging", &serde_json::json!({"item":effect.item_id,"staged_path":Location::Local(stage.path.clone()),"source":effect.source.as_ref().map(|path|Location::Local(path.clone()))}))?;
        }
        match operation {
            FileOperation::CreateFile { contents, .. } => {
                let mut file = atomic.create_new_file(&stage.dir, stage_name)?;
                write_owned(
                    &mut file,
                    contents.as_slice(),
                    &stage_path,
                    context,
                    &mut outputs,
                    progress,
                )?;
            }
            FileOperation::CreateDirectory { .. } => {
                atomic.create_new_dir(&stage.dir, stage_name)?;
                outputs.push(OutputIdentity {
                    path: stage_path.clone(),
                    identity: atomic.identity_at(&stage.dir, stage_name)?,
                });
            }
            FileOperation::Copy { .. } | FileOperation::Move { .. } => copy_object(
                source.as_mut().expect("opened source"),
                &stage.dir,
                stage_name,
                &stage_path,
                atomic,
                context,
                &mut outputs,
                progress,
            )?,
            FileOperation::Compress { .. } => {
                archive.expect("compression execution").stage(
                    atomic,
                    &stage,
                    std::mem::take(&mut compression_sources),
                    &destination,
                    context,
                    &mut outputs,
                )?;
            }
            _ => unreachable!(),
        }
        context.cancel.check()?;
        if let Some(source) = &source {
            source.check()?;
        }
        if let Some(store) = store {
            store.update_active_operation(
                &effect.operation_id,
                "staged",
                &serde_json::json!({"outputs":outputs}),
            )?;
        }
        Ok(())
    })();
    if let Err(error) = write_result {
        effect.warnings.extend(super::staging::cleanup_owned(
            &outputs,
            atomic,
            &stage.dir,
            &stage.path,
        ));
        return Err(error);
    }
    let staged_identity = &outputs
        .first()
        .ok_or_else(|| AppError::internal("Missing staged output identity"))?
        .identity;
    let commit_output = || {
        commit(
            atomic,
            &stage.dir,
            stage_name,
            staged_identity,
            &target,
            &destination,
            strategy,
            destination_identity.as_ref(),
            trash,
            context,
        )
    };
    let commit_result = if let Some(archive) =
        archive.filter(|_| matches!(operation, FileOperation::Compress { .. }))
    {
        super::archive::commit_authorized(archive, context, commit_output)
    } else {
        commit_output()
    };
    match commit_result {
        Ok(commit) => {
            for output in &mut outputs {
                let relative = output
                    .path
                    .strip_prefix(&stage_path)
                    .expect("staged output");
                output.path = if relative.as_os_str().is_empty() {
                    commit.path.clone()
                } else {
                    commit.path.join(relative)
                };
                if output.path == commit.path {
                    output.identity = commit.identity.clone();
                }
            }
            effect.outputs = outputs;
            effect.actual_destination = Some(commit.path);
            effect.destination_after = Some(commit.identity);
            effect.overwritten = commit.overwritten;
            effect.warnings.extend(commit.warnings);
            effect.outcome = match operation {
                FileOperation::Copy { .. } => ItemOutcome::Copied,
                FileOperation::Move { .. } => ItemOutcome::CopiedCrossDevice,
                _ => ItemOutcome::Created,
            };
            Ok(())
        }
        Err(error) => {
            effect.warnings.extend(super::staging::cleanup_owned(
                &outputs,
                atomic,
                &stage.dir,
                &stage.path,
            ));
            if error.kind == AppErrorKind::Conflict && strategy == ConflictStrategy::Skip {
                effect.outcome = ItemOutcome::SkippedConflict;
                Ok(())
            } else {
                Err(error)
            }
        }
    }
}
pub(super) fn open_confirmed_parent<A: AtomicFs>(
    plan: &OperationPlan,
    atomic: &A,
    path: &Path,
) -> Result<A::Dir> {
    let parent = atomic.open_root(path)?;
    plan.validate_parent_identity(
        path,
        &AnchoredDir(atomic.clone_dir_file(&parent)?).identity()?,
    )?;
    Ok(parent)
}
pub(super) struct Commit {
    pub path: PathBuf,
    pub identity: ObjectIdentity,
    pub overwritten: bool,
    pub warnings: Vec<AppError>,
}
#[allow(clippy::too_many_arguments)]
pub(super) fn commit<A: AtomicFs>(
    atomic: &A,
    source_parent: &A::Dir,
    source_name: &OsStr,
    source_identity: &ObjectIdentity,
    target: &A::Dir,
    destination: &Path,
    strategy: ConflictStrategy,
    expected: Option<&ObjectIdentity>,
    trash: &dyn TrashService,
    context: &OperationContext,
) -> Result<Commit> {
    context.cancel.check()?;
    if atomic.identity_at(source_parent, source_name)? != *source_identity {
        return Err(changed(Path::new(source_name)));
    }
    let parent = atomic.directory_path(target)?;
    let name = destination
        .file_name()
        .ok_or_else(|| changed(destination))?;
    if parent != destination.parent().expect("destination parent") {
        return Err(changed(destination));
    }
    let backup = if strategy == ConflictStrategy::Replace {
        verify_replacement(atomic, target, name, expected)?;
        if let Some(expected) = expected {
            let stage = PrivateStage::for_trash(atomic, target)?;
            let identity = stage.capture(target, name, expected)?;
            Some((stage, identity))
        } else {
            None
        }
    } else {
        None
    };
    let attempts = if strategy == ConflictStrategy::KeepBoth {
        1000
    } else {
        1
    };
    let mut result = Err(AppError::new(
        AppErrorKind::Conflict,
        "All 1000 destination names are occupied",
    )
    .at(destination));
    for index in 0..attempts {
        let candidate = candidate_name(name, index);
        match atomic.rename_no_replace(source_parent, source_name, target, &candidate) {
            Ok(()) => {
                result = match atomic.identity_at(target, &candidate) {
                    Ok(actual) if after_rename(&actual, source_identity) => Ok((candidate, actual)),
                    _ => {
                        let mut error = changed(&parent.join(&candidate));
                        if let Err(restore) =
                            atomic.rename_no_replace(target, &candidate, source_parent, source_name)
                        {
                            error.detail.push_str(&format!(
                                "; unconfirmed item retained at {}: {}",
                                parent.join(&candidate).display(),
                                restore.detail
                            ));
                        }
                        Err(error)
                    }
                };
                break;
            }
            Err(error)
                if error.kind == AppErrorKind::Conflict
                    && strategy == ConflictStrategy::KeepBoth =>
            {
                continue;
            }
            Err(error) => {
                result = Err(error);
                break;
            }
        }
    }
    match result {
        Ok((name, identity)) => {
            let mut warnings = Vec::new();
            if let Some((stage, identity)) = &backup
                && let Err(mut error) = stage.trash(OsStr::new("item"), identity, trash)
            {
                error.location = stage.retained_location(OsStr::new("item"), identity);
                warnings.push(error.with_code("CleanupPending"));
            }
            Ok(Commit {
                path: parent.join(name),
                identity,
                overwritten: backup.is_some(),
                warnings,
            })
        }
        Err(mut error) => {
            if let Some((stage, identity)) = backup {
                stage.restore(OsStr::new("item"), &identity, target, name, &mut error);
            }
            Err(error)
        }
    }
}
pub(super) fn existing<A: AtomicFs>(
    atomic: &A,
    parent: &A::Dir,
    name: &OsStr,
) -> Result<Option<ObjectIdentity>> {
    match atomic.identity_at(parent, name) {
        Ok(identity) => Ok(Some(identity)),
        Err(error) if error.kind == AppErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}
pub(super) fn verify_replacement<A: AtomicFs>(
    atomic: &A,
    parent: &A::Dir,
    name: &OsStr,
    expected: Option<&ObjectIdentity>,
) -> Result<()> {
    if existing(atomic, parent, name)?.as_ref() == expected {
        Ok(())
    } else {
        Err(changed(Path::new(name)))
    }
}
pub(crate) fn candidate_name(name: &OsStr, index: usize) -> OsString {
    if index == 0 {
        return name.to_owned();
    }
    let path = Path::new(name);
    let mut candidate = path.file_stem().unwrap_or(name).to_owned();
    candidate.push(if index == 1 {
        " copy".to_owned()
    } else {
        format!(" copy {index}")
    });
    if let Some(extension) = path.extension() {
        candidate.push(".");
        candidate.push(extension);
    }
    candidate
}
