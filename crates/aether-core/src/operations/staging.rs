//! One private namespace owns capture, recovery and deletion of temporary objects.
use crate::{
    AppError, AppErrorKind, FileKind, ObjectIdentity, OutputIdentity, Result,
    fs::anchored::{AnchoredDir, after_rename, changed},
    platform::{AtomicFs, TrashReceipt, TrashService},
};
use std::{
    ffi::{OsStr, OsString},
    path::{Path, PathBuf},
};

pub(crate) struct PrivateStage<'a, A: AtomicFs> {
    atomic: &'a A,
    parent: &'a A::Dir,
    pub dir: A::Dir,
    pub anchor: AnchoredDir,
    pub path: PathBuf,
    name: OsString,
    identity: ObjectIdentity,
}
impl<'a, A: AtomicFs> PrivateStage<'a, A> {
    pub fn new(atomic: &'a A, parent: &'a A::Dir) -> Result<Self> {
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
            parent,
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
            _ => {
                let mut error = changed(Path::new(name));
                self.restore(&self.dir, staged_name, from, name, &mut error);
                Err(error)
            }
        }
    }
    pub fn restore(
        &self,
        from: &A::Dir,
        staged_name: &OsStr,
        to: &A::Dir,
        name: &OsStr,
        error: &mut AppError,
    ) {
        if let Err(restore) = self.atomic.rename_no_replace(from, staged_name, to, name) {
            error.detail.push_str(&format!(
                "; recovery item retained at {}: {}",
                self.path.join(staged_name).display(),
                restore.detail
            ));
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
        trash.trash(&current_path.join(name))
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
        if let Ok(parent) = self.atomic.clone_dir_file(self.parent).map(AnchoredDir)
            && parent
                .identity_at(&self.name)
                .is_ok_and(|current| current.same_object(&self.identity))
        {
            let _ = parent.unlink(&self.name, true);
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
    let stage = PrivateStage::new(atomic, parent)?;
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
            receipt.original = atomic.directory_path(parent)?.join(name);
            Ok(receipt)
        }
        Err(mut error) => {
            stage.restore(&stage.dir, staged_name, parent, name, &mut error);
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
                stage.restore(&stage.dir, OsStr::new("item"), parent, name, &mut error);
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
