use super::{AppError, EntryKey, Location, Result};
use serde::{Deserialize, Serialize};
use std::{
    ffi::OsString,
    fs::Metadata,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Timestamp(pub i128);
impl Timestamp {
    pub fn from_system_time(time: SystemTime) -> Self {
        Self(match time.duration_since(UNIX_EPOCH) {
            Ok(d) => d.as_nanos() as i128,
            Err(e) => -(e.duration().as_nanos() as i128),
        })
    }
    pub fn milliseconds(self) -> i64 {
        (self.0 / 1_000_000).clamp(i64::MIN as i128, i64::MAX as i128) as i64
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum FileKind {
    File,
    Directory,
    Symlink,
    Other,
    RemoteUnknown,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ObjectIdentity {
    pub device: u64,
    pub inode: u64,
    pub kind: FileKind,
    pub size_bytes: u64,
    pub modified: Timestamp,
    pub changed: Timestamp,
    pub created: Option<Timestamp>,
}
impl ObjectIdentity {
    #[cfg(unix)]
    pub fn from_metadata(meta: &Metadata) -> Self {
        use std::os::unix::fs::MetadataExt;
        Self {
            device: meta.dev(),
            inode: meta.ino(),
            kind: kind_from_metadata(meta),
            size_bytes: meta.len(),
            modified: Timestamp(meta.mtime() as i128 * 1_000_000_000 + meta.mtime_nsec() as i128),
            changed: Timestamp(meta.ctime() as i128 * 1_000_000_000 + meta.ctime_nsec() as i128),
            created: meta.created().ok().map(Timestamp::from_system_time),
        }
    }
    pub fn same_object(&self, other: &Self) -> bool {
        self.device == other.device && self.inode == other.inode && self.kind == other.kind
    }
    pub fn read(path: &Path) -> Result<Self> {
        #[cfg(windows)]
        {
            crate::fs::windows::identity(&crate::fs::windows::open_object(path, false)?)
        }
        #[cfg(unix)]
        std::fs::symlink_metadata(path)
            .map(|m| Self::from_metadata(&m))
            .map_err(|e| AppError::from_io(&e, path))
    }
    pub fn from_file(file: &std::fs::File) -> Result<Self> {
        #[cfg(windows)]
        {
            crate::fs::windows::identity(file)
        }
        #[cfg(unix)]
        {
            file.metadata()
                .map(|m| Self::from_metadata(&m))
                .map_err(|e| AppError::from_io(&e, Path::new("opened object")))
        }
    }
    pub fn read_follow(path: &Path) -> Result<Self> {
        #[cfg(windows)]
        {
            Self::from_file(&crate::fs::windows::open_object(path, true)?)
        }
        #[cfg(unix)]
        {
            std::fs::metadata(path)
                .map(|m| Self::from_metadata(&m))
                .map_err(|e| AppError::from_io(&e, path))
        }
    }
}
pub fn kind_from_metadata(meta: &Metadata) -> FileKind {
    if meta.file_type().is_symlink() {
        FileKind::Symlink
    } else if meta.is_dir() {
        FileKind::Directory
    } else if meta.is_file() {
        FileKind::File
    } else {
        FileKind::Other
    }
}
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub struct EntryCapabilities {
    pub open: bool,
    pub preview: bool,
    pub copy: bool,
    pub move_item: bool,
    pub rename: bool,
    pub trash: bool,
    pub read_children: bool,
}
#[derive(Clone, Debug)]
pub struct FileEntry {
    pub key: EntryKey,
    pub path: PathBuf,
    pub name: OsString,
    pub display_name: String,
    pub kind: FileKind,
    pub is_dir: bool,
    pub is_symlink: bool,
    pub size_bytes: Option<u64>,
    pub size_is_approximate: bool,
    pub allocated_bytes: Option<u64>,
    pub modified: Option<Timestamp>,
    pub created: Option<Timestamp>,
    pub added: Option<Timestamp>,
    pub last_opened: Option<Timestamp>,
    pub capabilities: EntryCapabilities,
    pub identity: Option<ObjectIdentity>,
}
impl FileEntry {
    /// 虚拟条目没有本地路径，扩展名仍按叶名展示和排序。
    pub fn extension(&self) -> Option<&std::ffi::OsStr> {
        if matches!(self.key.0, Location::Snapshot(_)) {
            Path::new(&self.name).extension()
        } else {
            self.path.extension()
        }
    }

    pub fn display_parent(&self) -> Option<String> {
        match &self.key.0 {
            Location::Snapshot(item) => item.parent().map(|p| Location::Snapshot(p).display()),
            _ => self.path.parent().map(|path| path.display().to_string()),
        }
    }

    pub fn local_drop_target(&self) -> Option<PathBuf> {
        match &self.key.0 {
            Location::Local(path) if self.is_dir => Some(path.clone()),
            _ => None,
        }
    }

    pub fn from_path(path: &Path) -> Result<Self> {
        #[cfg(unix)]
        let meta = std::fs::symlink_metadata(path).map_err(|e| AppError::from_io(&e, path))?;
        #[cfg(unix)]
        let identity = ObjectIdentity::from_metadata(&meta);
        #[cfg(unix)]
        let allocated_bytes = Some(crate::os::allocated_bytes(&meta));
        #[cfg(windows)]
        let (meta, identity, allocated_bytes) = {
            let file = crate::fs::windows::open_object(path, false)?;
            let meta = file
                .metadata()
                .map_err(|error| AppError::from_io(&error, path))?;
            let identity = ObjectIdentity::from_file(&file)?;
            let allocated_bytes = meta
                .is_file()
                .then(|| crate::fs::windows::allocated_bytes(&file).ok())
                .flatten();
            (meta, identity, allocated_bytes)
        };
        let name = path.file_name().unwrap_or(path.as_os_str()).to_owned();
        // Navigation follows a user-selected link; the identity always describes the link itself.
        let is_symlink = identity.kind == FileKind::Symlink;
        let is_dir = meta.is_dir() || (is_symlink && path.is_dir());
        Ok(Self {
            key: EntryKey(Location::Local(path.to_owned())),
            path: path.to_owned(),
            display_name: name.to_string_lossy().into_owned(),
            name,
            kind: identity.kind,
            is_dir,
            is_symlink,
            size_bytes: (!is_dir).then_some(meta.len()),
            size_is_approximate: false,
            allocated_bytes: if is_dir { None } else { allocated_bytes },
            modified: Some(identity.modified),
            created: identity.created,
            added: None,
            last_opened: None,
            capabilities: EntryCapabilities {
                open: true,
                preview: !is_dir,
                copy: true,
                move_item: true,
                rename: true,
                trash: true,
                read_children: is_dir,
            },
            identity: Some(identity),
        })
    }
}
