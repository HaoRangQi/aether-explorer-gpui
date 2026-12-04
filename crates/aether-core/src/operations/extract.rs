//! ZIP 内容先完整验证、暂存，再复用普通文件操作的同名提交策略。
use super::{
    OperationPlan,
    execute::{commit, existing, verify_replacement},
    staging::{PrivateStage, cleanup_owned},
};
use crate::{
    AppError, AppErrorKind, ConflictStrategy, ItemOutcome, OperationContext, OperationEffect,
    OutputIdentity, Result,
    fs::anchored::{AnchoredDir, Source},
    platform::{AtomicFs, TrashService},
};
use std::{collections::BTreeMap, ffi::OsString};

pub(super) fn execute<A: AtomicFs>(
    plan: &OperationPlan,
    source: Source,
    root: &A::Dir,
    atomic: &A,
    trash: &dyn TrashService,
    context: &OperationContext,
    effect: &mut OperationEffect,
) -> Result<()> {
    let output_path = atomic.directory_path(root)?;
    effect.destination_parent_identity =
        Some(AnchoredDir(atomic.clone_dir_file(root)?).identity()?);
    // 替换必须匹配用户确认时的对象，不能覆盖确认后其他程序创建的内容。
    for (name, expected) in &plan.extraction_destinations {
        let path = output_path.join(name);
        let name = name.as_os_str();
        if plan.conflict == ConflictStrategy::Replace {
            verify_replacement(atomic, root, name, expected.as_ref())?;
        } else if plan.conflict == ConflictStrategy::Abort
            && existing(atomic, root, name)?.is_some()
        {
            return Err(
                AppError::new(AppErrorKind::Conflict, "Destination already exists")
                    .with_code("operation.destination_exists")
                    .at(path),
            );
        }
    }
    let stage = PrivateStage::new(atomic, root)?;
    let outputs = crate::archive::extract_zip_anchored(
        source,
        &stage.dir,
        &stage.path,
        Default::default(),
        atomic,
        context,
    )?;
    let mut groups = BTreeMap::<OsString, Vec<OutputIdentity>>::new();
    for output in outputs {
        let name = output
            .path
            .strip_prefix(&stage.path)
            .expect("staged output")
            .components()
            .next()
            .expect("output name")
            .as_os_str()
            .to_owned();
        groups.entry(name).or_default().push(output);
    }
    let mut skipped = false;
    let mut failure: Option<AppError> = None;
    for (name, outputs) in groups {
        let destination = output_path.join(&name);
        let staged_path = stage.path.join(&name);
        let result = if let Some(error) = &failure {
            Err(error.clone())
        } else {
            commit(
                atomic,
                &stage.dir,
                &name,
                &outputs[0].identity,
                root,
                &destination,
                plan.conflict,
                plan.extraction_destinations
                    .get(std::path::Path::new(&name))
                    .and_then(Option::as_ref),
                trash,
                context,
            )
        };
        match result {
            Ok(committed) => {
                for mut output in outputs {
                    let relative = output.path.strip_prefix(&staged_path).expect("staged tree");
                    let is_root = relative.as_os_str().is_empty();
                    output.path = if is_root {
                        committed.path.clone()
                    } else {
                        committed.path.join(relative)
                    };
                    if is_root {
                        output.identity = committed.identity.clone();
                    }
                    effect.outputs.push(output);
                }
                effect.overwritten |= committed.overwritten;
                effect.warnings.extend(committed.warnings);
                effect.actual_destination = Some(output_path.clone());
                effect.destination_after =
                    Some(AnchoredDir(atomic.clone_dir_file(root)?).identity()?);
            }
            Err(error) => {
                effect
                    .warnings
                    .extend(cleanup_owned(&outputs, atomic, &stage.dir, &stage.path));
                if error.kind == AppErrorKind::Conflict && plan.conflict == ConflictStrategy::Skip {
                    skipped = true;
                } else {
                    failure.get_or_insert(error);
                }
            }
        }
    }
    if let Some(error) = failure {
        return Err(error);
    }
    effect.outcome = if effect.outputs.is_empty() && skipped {
        ItemOutcome::SkippedConflict
    } else {
        ItemOutcome::Created
    };
    Ok(())
}
