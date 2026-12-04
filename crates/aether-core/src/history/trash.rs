//! 废纸篓回执只授权单个项目；恢复继续使用私有暂存和不覆盖提交。
use crate::{
    AppError, AppErrorKind, Location, OperationEffect, Result,
    fs::anchored::{after_rename, changed},
    operations::staging::PrivateStage,
    platform::AtomicFs,
};
use std::ffi::OsStr;

pub(super) fn restore<A: AtomicFs>(
    effect: &mut OperationEffect,
    atomic: &A,
    mut checkpoint: impl FnMut(&OperationEffect) -> Result<()>,
) -> Result<()> {
    let original = effect
        .source
        .clone()
        .ok_or_else(|| AppError::new(AppErrorKind::Unsupported, "Missing original path"))?;
    let destination = effect
        .actual_destination
        .clone()
        .ok_or_else(|| changed(&original))?;
    let expected = effect
        .destination_after
        .clone()
        .ok_or_else(|| changed(&destination))?;
    let parent_identity = effect
        .source_parent_identity
        .as_ref()
        .ok_or_else(|| changed(&original))?;
    let parent = super::checked_parent(
        atomic,
        original.parent().ok_or_else(|| changed(&original))?,
        parent_identity,
    )?;
    let name = original.file_name().ok_or_else(|| changed(&original))?;
    match atomic.identity_at(&parent, name) {
        Ok(_) => {
            return Err(
                AppError::new(AppErrorKind::Conflict, "The original path is occupied")
                    .with_code("undo.destination_exists")
                    .at(&original),
            );
        }
        Err(error) if error.kind == AppErrorKind::NotFound => {}
        Err(error) => return Err(error),
    }
    let stage = PrivateStage::new(atomic, &parent)?;
    let recovery = stage.path.join("item");
    effect.undo_pending = Some(Location::Local(recovery.clone()));
    checkpoint(effect)?;
    let captured = stage
        .anchor
        .capture_receipt(&destination, &expected, &recovery);
    effect.undo_pending = None;
    let identity = match captured {
        Ok(identity) => identity,
        Err(error) => {
            checkpoint(effect)?;
            return Err(error);
        }
    };
    // 如最终位置被并发占用，保留可重试的精确恢复位置。
    effect.actual_destination = Some(recovery);
    effect.destination_after = Some(identity.clone());
    checkpoint(effect)?;
    atomic.rename_no_replace(&stage.dir, OsStr::new("item"), &parent, name)?;
    let actual = atomic.identity_at(&parent, name)?;
    if !after_rename(&actual, &identity) {
        return Err(changed(&original));
    }
    effect.actual_destination = Some(original);
    effect.destination_after = Some(actual);
    Ok(())
}
