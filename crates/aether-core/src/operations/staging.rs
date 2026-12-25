//! One private namespace owns capture, recovery and deletion of temporary objects.
use crate::{
    AppError, AppErrorKind, FileKind, Location, ObjectIdentity, OutputIdentity, Result,
    fs::anchored::{AnchoredDir, after_rename, changed},
    platform::{AtomicFs, TrashReceipt, TrashService},
};
use std::{
    ffi::{OsStr, OsString},
    path::{Path, PathBuf},
};

pub(crate) struct PrivateStage<'a, A: AtomicFs> {
    atomic: &'a A,
    parent: AnchoredDir,
    pub dir: A::Dir,
    pub anchor: AnchoredDir,
    pub path: PathBuf,
    name: OsString,
    identity: ObjectIdentity,
}
impl<'a, A: AtomicFs> PrivateStage<'a, A> {
    pub fn for_trash(atomic: &'a A, parent: &A::Dir) -> Result<Self> {
        let trusted = atomic.trash_stage_parent(parent)?;
        Self::new(atomic, trusted.as_ref().unwrap_or(parent))
    }
    pub fn new(atomic: &'a A, parent: &A::Dir) -> Result<Self> {
        let parent_anchor = AnchoredDir(atomic.clone_dir_file(parent)?);
        let name = OsString::from(format!(".aether-{}", uuid::Uuid::new_v4()));
        let dir = atomic.create_new_dir(parent, &name)?;
        let anchor = AnchoredDir(atomic.clone_dir_file(&dir)?);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            anchor
                .0
                .set_permissions(std::fs::Permissions::from_mode(0o700))
                .map_err(|error| AppError::from_io(&error, Path::new(&name)))?;
        }
        let identity = anchor.identity()?;
        if !identity.same_object(&atomic.identity_at(parent, &name)?) {
            return Err(changed(Path::new(&name)));
        }
        let path = atomic.directory_path(&dir)?;
        Ok(Self {
            atomic,
            parent: parent_anchor,
            dir,
            anchor,
            path,
            name,
            identity,
        })
    }
    pub fn capture(
        &self,
        from: &A::Dir,
        name: &OsStr,
        expected: &ObjectIdentity,
    ) -> Result<ObjectIdentity> {
        self.capture_as(from, name, OsStr::new("item"), expected)
    }
    fn capture_as(
        &self,
        from: &A::Dir,
        name: &OsStr,
        staged_name: &OsStr,
        expected: &ObjectIdentity,
    ) -> Result<ObjectIdentity> {
        if self.atomic.identity_at(from, name)? != *expected {
            return Err(changed(Path::new(name)));
        }
        self.atomic
            .rename_no_replace(from, name, &self.dir, staged_name)?;
        let actual = self.anchor.identity_at(staged_name);
        match actual {
            Ok(actual) if after_rename(&actual, expected) => Ok(actual),
            actual => {
                let mut error = changed(Path::new(name));
                // 未通过捕获校验时，只能原样退回刚搬进来的项目，不交给废纸篓。
                self.restore(
                    staged_name,
                    actual.as_ref().unwrap_or(expected),
                    from,
                    name,
                    &mut error,
                );
                Err(error)
            }
        }
    }
    pub fn retained_location(&self, name: &OsStr, expected: &ObjectIdentity) -> Option<Location> {
        let path = self.atomic.directory_path(&self.dir).ok()?.join(name);
        let current = self.anchor.identity_at(name).ok()?;
        (current.same_object(expected) && ObjectIdentity::read(&path).ok()? == current)
            .then_some(Location::Local(path))
    }
    pub fn restore(
        &self,
        staged_name: &OsStr,
        expected: &ObjectIdentity,
        to: &A::Dir,
        name: &OsStr,
        error: &mut AppError,
    ) {
        // 系统可能已经移动了项目才返回错误。不能退回后来占用同名位置的文件。
        if self
            .anchor
            .identity_at(staged_name)
            .is_ok_and(|item| item.same_object(expected))
        {
            match self
                .atomic
                .rename_no_replace(&self.dir, staged_name, to, name)
            {
                Ok(()) => return,
                Err(restore) => error
                    .detail
                    .push_str(&format!("; restore failed: {}", restore.detail)),
            }
        }
        error.location = self.retained_location(staged_name, expected);
        if let Some(Location::Local(recovery)) = &error.location {
            error.detail.push_str(&format!(
                "; recovery item retained at {}",
                recovery.display()
            ));
            error.code = "operation.recovery_retained".into();
        } else {
            error.code = "operation.recovery_unverified".into();
        }
    }
    pub fn trash(
        &self,
        name: &OsStr,
        expected: &ObjectIdentity,
        trash: &dyn TrashService,
    ) -> Result<TrashReceipt> {
        let _guard = self.atomic.directory_path_guard(&self.dir)?;
        if self.anchor.identity_at(name)? != *expected {
            return Err(changed(&self.path.join(name)));
        }
        let current_path = self.atomic.directory_path(&self.dir)?;
        trash.trash_verified(&current_path.join(name), expected)
    }
    pub fn remove(&self, name: &OsStr, expected: &ObjectIdentity) -> Result<()> {
        let current = self.anchor.identity_at(name)?;
        if !after_rename(&current, expected) {
            return Err(changed(&self.path.join(name)));
        }
        self.anchor
            .unlink(name, expected.kind == FileKind::Directory)
    }
}
impl<A: AtomicFs> Drop for PrivateStage<'_, A> {
    fn drop(&mut self) {
        // rmdir can only remove an empty stage; recovery objects are deliberately retained.
        if self
            .parent
            .identity_at(&self.name)
            .is_ok_and(|current| current.same_object(&self.identity))
        {
            let _ = self.parent.unlink(&self.name, true);
        }
    }
}

pub(crate) fn trash_verified<A: AtomicFs>(
    parent: &A::Dir,
    name: &OsStr,
    expected: &ObjectIdentity,
    require_empty: bool,
    atomic: &A,
    trash: &dyn TrashService,
) -> Result<TrashReceipt> {
    let original = atomic.directory_path(parent)?.join(name);
    let stage = PrivateStage::for_trash(atomic, parent)?;
    let moved = stage.capture_as(parent, name, name, expected)?;
    let staged_name = name;
    let check = (|| {
        if require_empty
            && moved.kind == FileKind::Directory
            && !stage.anchor.child(staged_name)?.entries()?.is_empty()
        {
            return Err(AppError::new(
                AppErrorKind::SourceChanged,
                "Output directory contains unrecorded children",
            ));
        }
        stage.trash(staged_name, &moved, trash)
    })();
    match check {
        Ok(mut receipt) => {
            receipt.original = original;
            Ok(receipt)
        }
        Err(mut error) => {
            error.location = Some(Location::Local(original));
            stage.restore(staged_name, &moved, parent, name, &mut error);
            Err(error)
        }
    }
}

/// Capture each recorded object before deletion. Replacements are restored with no-replace.
/// Parent directory revisions may change as our own children are removed; inode identity may not.
pub(crate) fn cleanup_owned<A: AtomicFs>(
    outputs: &[OutputIdentity],
    atomic: &A,
    root: &A::Dir,
    root_path: &Path,
) -> Vec<AppError> {
    let mut errors = Vec::new();
    for output in outputs.iter().rev() {
        let result = (|| {
            let parent_path = output.path.parent().ok_or_else(|| changed(&output.path))?;
            let name = output
                .path
                .file_name()
                .ok_or_else(|| changed(&output.path))?;
            let relative = parent_path
                .strip_prefix(root_path)
                .map_err(|_| changed(&output.path))?;
            let mut handles = Vec::new();
            for component in relative.components() {
                let std::path::Component::Normal(name) = component else {
                    return Err(changed(&output.path));
                };
                let parent = handles.last().unwrap_or(root);
                handles.push(atomic.open_child_no_follow(parent, name)?);
            }
            let parent = handles.last().unwrap_or(root);
            let current = atomic.identity_at(parent, name)?;
            let valid = if current.kind == FileKind::Directory {
                current.same_object(&output.identity)
            } else {
                current == output.identity
            };
            if !valid {
                return Err(changed(&output.path));
            }
            let stage = PrivateStage::new(atomic, parent)?;
            let captured = stage.capture(parent, name, &current)?;
            if let Err(mut error) = stage.remove(OsStr::new("item"), &captured) {
                stage.restore(OsStr::new("item"), &captured, parent, name, &mut error);
                return Err(error);
            }
            Ok(())
        })();
        if let Err(error) = result {
            errors.push(error.with_code("CleanupPending"));
        }
    }
    errors
}
