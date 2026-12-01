use super::{FileOperation, OperationPlan, prepare_operation};
use crate::{AppError, AppErrorKind, ConflictStrategy, ObjectIdentity, Result};
use std::{collections::HashSet, path::PathBuf};

/// Prepare the exact objects selected before a destination chooser was opened.
pub fn prepare_transfer(
    sources: &[(PathBuf, ObjectIdentity)],
    target_dir: PathBuf,
    moving: bool,
    conflict: ConflictStrategy,
) -> Result<OperationPlan> {
    let paths = sources.iter().map(|(path, _)| path.clone()).collect();
    let operation = if moving {
        FileOperation::Move {
            sources: paths,
            target_dir,
        }
    } else {
        FileOperation::Copy {
            sources: paths,
            target_dir,
        }
    };
    let plan = prepare_operation(operation, conflict)?;
    for (path, identity) in sources {
        plan.validate_source_identity(path, identity)?;
    }
    let mut destinations = HashSet::new();
    if matches!(
        conflict,
        ConflictStrategy::Abort | ConflictStrategy::Replace
    ) {
        for item in plan.items() {
            if let Some(path) = &item.destination
                && !destinations.insert(path)
            {
                return Err(AppError::new(
                    AppErrorKind::Conflict,
                    "Selected sources share a name. Choose Keep both or Skip.",
                )
                .at(path));
            }
        }
    }
    Ok(plan)
}
