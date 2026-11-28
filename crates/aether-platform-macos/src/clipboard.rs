use aether_core::{
    AppError, AppErrorKind, Result,
    platform::{ClipboardSnapshot, TransferIntent},
};
use objc2::{ClassType, rc::Retained, runtime::ProtocolObject};
use objc2_app_kit::{NSPasteboard, NSPasteboardWriting};
use objc2_foundation::{NSArray, NSString, NSURL};
use std::{
    marker::PhantomData,
    os::unix::fs::MetadataExt,
    path::{Path, PathBuf},
    rc::Rc,
};

#[derive(Clone, Debug, PartialEq, Eq)]
struct Identity {
    dev: u64,
    ino: u64,
    size: u64,
    mtime: i64,
    nanos: i64,
}
fn identity(path: &Path) -> Result<Identity> {
    let m = std::fs::symlink_metadata(path).map_err(|e| super::io_error(e, path))?;
    Ok(Identity {
        dev: m.dev(),
        ino: m.ino(),
        size: m.len(),
        mtime: m.mtime(),
        nanos: m.mtime_nsec(),
    })
}
struct CutState {
    count: i64,
    token: String,
    files: Vec<(PathBuf, Identity)>,
}

/// Keep exactly one instance in the application's main-thread services.
#[derive(Default)]
pub struct FileClipboard {
    cut: Option<CutState>,
    pasteboard_name: Option<String>,
    _main_thread: PhantomData<Rc<()>>,
}

impl FileClipboard {
    pub fn new() -> Self {
        Self::default()
    }
    /// Isolated pasteboard for native fixtures; does not modify user clipboard.
    pub fn named(name: impl Into<String>) -> Self {
        Self {
            pasteboard_name: Some(name.into()),
            ..Default::default()
        }
    }
    fn board(&self) -> Retained<NSPasteboard> {
        match &self.pasteboard_name {
            Some(name) => NSPasteboard::pasteboardWithName(&NSString::from_str(name)),
            None => NSPasteboard::generalPasteboard(),
        }
    }

    pub fn write_files(
        &mut self,
        paths: &[PathBuf],
        intent: TransferIntent,
    ) -> Result<ClipboardSnapshot> {
        super::main_thread()?;
        if paths.is_empty() {
            return Err(AppError::new(
                AppErrorKind::InvalidPath,
                "No files selected",
            ));
        }
        let urls = paths
            .iter()
            .map(|p| super::workspace::file_url(p))
            .collect::<Result<Vec<_>>>()?;
        let identities = paths
            .iter()
            .map(|p| identity(p).map(|i| (p.clone(), i)))
            .collect::<Result<Vec<_>>>()?;
        let objects: Vec<&ProtocolObject<dyn NSPasteboardWriting>> = urls
            .iter()
            .map(|url| ProtocolObject::from_ref(&**url))
            .collect();
        let board = self.board();
        board.clearContents();
        self.cut = None;
        if !board.writeObjects(&NSArray::from_slice(&objects)) {
            return Err(AppError::new(
                AppErrorKind::Internal,
                "Could not publish file URLs to clipboard",
            ));
        }
        let count = board.changeCount() as i64;
        let token = (intent == TransferIntent::Cut).then(|| uuid::Uuid::new_v4().to_string());
        if let Some(token) = token.as_ref() {
            self.cut = Some(CutState {
                count,
                token: token.clone(),
                files: identities,
            });
        }
        Ok(ClipboardSnapshot {
            paths: paths.to_vec(),
            intent,
            change_count: count,
            internal_token: token,
        })
    }

    pub fn read_files(&mut self) -> Result<Option<ClipboardSnapshot>> {
        super::main_thread()?;
        let board = self.board();
        let count = board.changeCount() as i64;
        if self.cut.as_ref().is_some_and(|cut| cut.count != count) {
            self.cut = None;
        }
        let classes = NSArray::from_slice(&[NSURL::class()]);
        let objects = unsafe { board.readObjectsForClasses_options(&classes, None) };
        let mut paths = Vec::new();
        if let Some(objects) = objects {
            for obj in objects {
                if let Some(url) = obj.downcast_ref::<NSURL>()
                    && url.isFileURL()
                {
                    paths.push(super::workspace::url_path(url)?);
                }
            }
        }
        // Legacy Finder clients may only offer NSFilenamesPboardType.
        if paths.is_empty()
            && let Some(list) =
                board.propertyListForType(&NSString::from_str("NSFilenamesPboardType"))
            && let Some(list) = list.downcast_ref::<NSArray>()
        {
            for item in list {
                if let Some(value) = item.downcast_ref::<NSString>() {
                    paths.push(PathBuf::from(value.to_string()));
                }
            }
        }
        paths.retain(|p| p.is_absolute());
        if paths.is_empty() {
            return Ok(None);
        }
        let internal = self
            .cut
            .as_ref()
            .filter(|cut| cut.files.iter().map(|(p, _)| p).eq(paths.iter()));
        Ok(Some(ClipboardSnapshot {
            paths,
            intent: if internal.is_some() {
                TransferIntent::Cut
            } else {
                TransferIntent::Copy
            },
            change_count: count,
            internal_token: internal.map(|cut| cut.token.clone()),
        }))
    }

    pub fn validate_snapshot(&self, snapshot: &ClipboardSnapshot) -> Result<()> {
        super::main_thread()?;
        if self.board().changeCount() as i64 != snapshot.change_count {
            return Err(AppError::new(
                AppErrorKind::SourceChanged,
                "Clipboard contents changed",
            ));
        }
        if snapshot.intent == TransferIntent::Cut {
            let cut = self
                .cut
                .as_ref()
                .filter(|c| {
                    Some(&c.token) == snapshot.internal_token.as_ref()
                        && c.count == snapshot.change_count
                })
                .ok_or_else(|| {
                    AppError::new(AppErrorKind::SourceChanged, "Cut authorization expired")
                })?;
            if !cut
                .files
                .iter()
                .map(|(path, _)| path)
                .eq(snapshot.paths.iter())
            {
                return Err(AppError::new(
                    AppErrorKind::SourceChanged,
                    "Cut source set changed",
                ));
            }
            for (path, previous) in &cut.files {
                if identity(path)? != *previous {
                    return Err(AppError::new(
                        AppErrorKind::SourceChanged,
                        "A cut source changed",
                    ));
                }
            }
        }
        Ok(())
    }

    /// Only feed items whose actual core outcome is Moved. Failed and
    /// CopiedCrossDevice items remain available for retry.
    pub fn consume_moved(&mut self, snapshot: &ClipboardSnapshot, moved: &[PathBuf]) -> Result<()> {
        super::main_thread()?;
        let board = self.board();
        if board.changeCount() as i64 != snapshot.change_count {
            self.cut = None;
            return Ok(());
        }
        if self.cut.as_ref().map(|c| c.token.as_str()) != snapshot.internal_token.as_deref()
            || snapshot.intent != TransferIntent::Cut
        {
            return Ok(());
        }
        let remaining: Vec<_> = snapshot
            .paths
            .iter()
            .filter(|p| !moved.contains(p))
            .cloned()
            .collect();
        if remaining.is_empty() {
            board.clearContents();
            self.cut = None;
        } else {
            self.write_files(&remaining, TransferIntent::Cut)?;
        }
        Ok(())
    }

    pub fn read_text(&self) -> Result<Option<String>> {
        super::main_thread()?;
        Ok(self
            .board()
            .stringForType(&NSString::from_str("public.utf8-plain-text"))
            .map(|s| s.to_string()))
    }
    pub fn write_text(&mut self, value: &str) -> Result<()> {
        super::main_thread()?;
        self.cut = None;
        write_to_board(&self.board(), value)
    }
}

pub fn read_text() -> Result<Option<String>> {
    super::main_thread()?;
    Ok(NSPasteboard::generalPasteboard()
        .stringForType(&NSString::from_str("public.utf8-plain-text"))
        .map(|s| s.to_string()))
}
pub fn write_text(value: &str) -> Result<()> {
    super::main_thread()?;
    write_to_board(&NSPasteboard::generalPasteboard(), value)
}
fn write_to_board(board: &NSPasteboard, value: &str) -> Result<()> {
    board.clearContents();
    if board.setString_forType(
        &NSString::from_str(value),
        &NSString::from_str("public.utf8-plain-text"),
    ) {
        Ok(())
    } else {
        Err(AppError::new(
            AppErrorKind::Internal,
            "Clipboard rejected text",
        ))
    }
}
