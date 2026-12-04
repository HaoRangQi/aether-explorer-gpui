//! Recursive copies read only from held no-follow source descriptors.
use crate::{fs::anchored::Source, platform::AtomicFs, *};
use std::{
    ffi::OsStr,
    fs::File,
    io::{Read, Write},
    path::Path,
    time::{Duration, Instant},
};

pub(super) fn copy_object<A: AtomicFs>(
    source: &mut Source,
    parent: &A::Dir,
    name: &OsStr,
    destination: &Path,
    atomic: &A,
    context: &OperationContext,
    outputs: &mut Vec<OutputIdentity>,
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
        .and_then(|_| write_owned(&mut target, input, destination, context, outputs));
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
) -> Result<()> {
    let mut buffer = vec![0; 1024 * 1024];
    let mut completed = 0;
    let mut last = Instant::now();
    let result = (|| -> Result<()> {
        loop {
            context.cancel.check()?;
            let read = input
                .read(&mut buffer)
                .map_err(|e| AppError::from_io(&e, path))?;
            if read == 0 {
                break;
            }
            file.write_all(&buffer[..read])
                .map_err(|e| AppError::from_io(&e, path))?;
            completed += read as u64;
            if last.elapsed() >= Duration::from_millis(50) {
                context.report(Progress {
                    bytes_completed: completed,
                    phase: "Copying".into(),
                    ..Default::default()
                });
                last = Instant::now();
            }
        }
        file.sync_all().map_err(|e| AppError::from_io(&e, path))?;
        Ok(())
    })();
    outputs.push(OutputIdentity {
        path: path.into(),
        identity: ObjectIdentity::from_file(file)?,
    });
    result
}
