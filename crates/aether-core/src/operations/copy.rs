//! Recursive copies read only from held no-follow source descriptors.
use crate::{fs::anchored::Source, platform::AtomicFs, *};
use std::{
    ffi::OsStr,
    fs::File,
    io::{Read, Write},
    path::Path,
    time::{Duration, Instant},
};

pub(super) fn operation_progress(plan: &super::OperationPlan) -> Progress {
    let bytes_total = match plan.operation() {
        super::FileOperation::Copy { .. } => plan.items().iter().try_fold(0u64, |total, item| {
            let identity = item.source_identity.as_ref()?;
            match identity.kind {
                FileKind::File => total.checked_add(identity.size_bytes),
                FileKind::Symlink => Some(total),
                _ => None,
            }
        }),
        super::FileOperation::CreateFile { contents, .. } => Some(contents.len() as u64),
        _ => None,
    };
    Progress {
        bytes_total,
        items_total: Some(plan.items().len()),
        phase: "Preparing".into(),
        ..Default::default()
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn copy_object<A: AtomicFs>(
    source: &mut Source,
    parent: &A::Dir,
    name: &OsStr,
    destination: &Path,
    atomic: &A,
    context: &OperationContext,
    outputs: &mut Vec<OutputIdentity>,
    progress: &mut Progress,
) -> Result<()> {
    context.cancel.check()?;
    if let Some(link) = &source.link {
        atomic.create_new_symlink_with_kind(
            parent,
            name,
            link,
            crate::os::symlink_is_directory(source.file.as_ref())?,
        )?;
        outputs.push(OutputIdentity {
            path: destination.into(),
            identity: atomic.identity_at(parent, name)?,
        });
        return source.check();
    }
    if source.identity.kind == FileKind::Directory {
        let source_dir = source.directory()?;
        let child = atomic.create_new_dir(parent, name)?;
        let ordinal = outputs.len();
        outputs.push(OutputIdentity {
            path: destination.into(),
            identity: atomic.identity_at(parent, name)?,
        });
        let result = (|| {
            for child_name in source_dir.entries()? {
                context.cancel.check()?;
                let mut entry = Source::at(
                    source.directory()?,
                    &child_name,
                    &source.path.join(&child_name),
                    None,
                )?;
                copy_object(
                    &mut entry,
                    &child,
                    &child_name,
                    &destination.join(&child_name),
                    atomic,
                    context,
                    outputs,
                    progress,
                )?;
            }
            atomic.copy_directory_metadata(source.file.as_ref().expect("directory fd"), &child)?;
            source.check()
        })();
        if let Ok(identity) = atomic.identity_at(parent, name)
            && identity.same_object(&outputs[ordinal].identity)
        {
            outputs[ordinal].identity = identity;
        }
        return result;
    }
    let mut target = atomic.create_new_file(parent, name)?;
    let input = source.file.as_mut().expect("source file");
    let result = atomic
        .copy_file_metadata(input, &target)
        .and_then(|_| write_owned(&mut target, input, destination, context, outputs, progress));
    if outputs
        .last()
        .is_none_or(|output| output.path != destination)
    {
        outputs.push(OutputIdentity {
            path: destination.into(),
            identity: crate::fs::anchored::identity(&target)?,
        });
    }
    result?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        target
            .set_permissions(std::fs::Permissions::from_mode(source.mode))
            .map_err(|error| AppError::from_io(&error, destination))?;
    }
    outputs.last_mut().expect("file output").identity = crate::fs::anchored::identity(&target)?;
    source.check()
}
pub(super) fn write_owned(
    file: &mut File,
    mut input: impl Read,
    path: &Path,
    context: &OperationContext,
    outputs: &mut Vec<OutputIdentity>,
    progress: &mut Progress,
) -> Result<()> {
    let mut buffer = vec![0; 1024 * 1024];
    let mut last = Instant::now();
    progress.phase = "Copying".into();
    context.report(progress.clone());
    let result = (|| -> Result<()> {
        loop {
            context.cancel.check()?;
            let read = input
                .read(&mut buffer)
                .map_err(|e| AppError::from_io(&e, path))?;
            if read == 0 {
                break;
            }
            context.cancel.check()?;
            file.write_all(&buffer[..read])
                .map_err(|e| AppError::from_io(&e, path))?;
            progress.bytes_completed = progress.bytes_completed.saturating_add(read as u64);
            if last.elapsed() >= Duration::from_millis(50) {
                context.report(progress.clone());
                last = Instant::now();
            }
        }
        context.cancel.check()?;
        progress.phase = "Syncing".into();
        context.report(progress.clone());
        file.sync_all().map_err(|e| AppError::from_io(&e, path))?;
        Ok(())
    })();
    outputs.push(OutputIdentity {
        path: path.into(),
        identity: ObjectIdentity::from_file(file)?,
    });
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cancellation_during_read_prevents_the_next_write() {
        struct CancelOnRead(CancelToken);
        impl Read for CancelOnRead {
            fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
                buffer[..4].copy_from_slice(b"data");
                self.0.cancel();
                Ok(4)
            }
        }
        let mut file = tempfile::tempfile().unwrap();
        let cancel = CancelToken::new();
        let context = OperationContext::new(cancel.clone());
        let mut outputs = Vec::new();
        let error = write_owned(
            &mut file,
            CancelOnRead(cancel),
            Path::new("owned-output"),
            &context,
            &mut outputs,
            &mut Progress::default(),
        )
        .unwrap_err();
        assert_eq!(error.kind, AppErrorKind::Cancelled);
        assert_eq!(file.metadata().unwrap().len(), 0);
        assert_eq!(outputs.len(), 1);
    }
}
