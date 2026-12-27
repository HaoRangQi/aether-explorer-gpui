//! Windows 句柄级文件系统原语；目录操作不重新解析已确认的父路径。
use crate::{AppError, FileKind, ObjectIdentity, Result, Timestamp};
use cap_fs_ext::{DirExt, FollowSymlinks, OpenOptionsFollowExt};
use cap_std::fs::{Dir, OpenOptions, OpenOptionsExt};
use std::{
    ffi::OsStr,
    fs::File,
    os::windows::{
        ffi::{OsStrExt, OsStringExt},
        fs::OpenOptionsExt as _,
        io::AsRawHandle,
    },
    path::{Path, PathBuf},
};
use windows_sys::Win32::{
    Foundation::{FILETIME, HANDLE},
    Storage::FileSystem::*,
};

fn io(error: std::io::Error, path: &Path) -> AppError {
    AppError::from_io(&error, path)
}
fn handle(file: &File) -> HANDLE {
    file.as_raw_handle()
}

/// 从已打开对象读取实际分配，包括压缩和稀疏文件，不用逻辑长度代替。
pub fn allocated_bytes(file: &File) -> Result<u64> {
    let mut info = FILE_COMPRESSION_INFO::default();
    if unsafe {
        GetFileInformationByHandleEx(
            handle(file),
            FileCompressionInfo,
            (&mut info as *mut FILE_COMPRESSION_INFO).cast(),
            std::mem::size_of::<FILE_COMPRESSION_INFO>() as u32,
        )
    } == 0
    {
        return Err(io(
            std::io::Error::last_os_error(),
            Path::new("opened file allocation"),
        ));
    }
    Ok(info.CompressedFileSize.max(0) as u64)
}
pub fn open_object(path: &Path, follow: bool) -> Result<File> {
    File::options()
        .access_mode(FILE_READ_ATTRIBUTES)
        .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE)
        .custom_flags(
            FILE_FLAG_BACKUP_SEMANTICS
                | if follow {
                    0
                } else {
                    FILE_FLAG_OPEN_REPARSE_POINT
                },
        )
        .open(path)
        .map_err(|e| io(e, path))
}
pub fn open_directory(path: &Path) -> Result<File> {
    let file = File::options()
        .read(true)
        .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS)
        .open(path)
        .map_err(|e| io(e, path))?;
    require_directory(file, path)
}
fn directory(parent: &File) -> Result<Dir> {
    directory_path_guard(parent).map(Dir::from_std_file)
}
pub fn directory_path_guard(parent: &File) -> Result<File> {
    // cap-std 的部分 Windows 操作使用路径；仅在这些调用期间锁住目录位置。
    // ReOpenFile 对普通目录也可能返回拒绝访问。取原句柄的当前位置，
    // 锁定后再核对卷和文件 ID，不能把路径上后来出现的目录当作原目录。
    let expected = identity(parent)?;
    let path = directory_path(parent)?;
    let guard = File::options()
        .read(true)
        .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
        .open(&path)
        .map_err(|e| io(e, &path))?;
    if expected.kind != FileKind::Directory || !expected.same_object(&identity(&guard)?) {
        return Err(AppError::new(
            crate::AppErrorKind::SourceChanged,
            "Directory changed before it could be locked",
        )
        .at(&path));
    }
    Ok(guard)
}
fn require_directory(file: File, path: &Path) -> Result<File> {
    if identity(&file)?.kind != FileKind::Directory {
        return Err(io(std::io::ErrorKind::NotADirectory.into(), path));
    }
    Ok(file)
}
pub fn child_directory(parent: &File, name: &OsStr) -> Result<File> {
    let file = open_child(parent, name, FILE_GENERIC_READ)?;
    require_directory(file, Path::new(name))
}
pub fn open_child(parent: &File, name: &OsStr, access: u32) -> Result<File> {
    crate::validate_child_name(name)?;
    let mut options = OpenOptions::new();
    options
        .access_mode(access)
        .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
        .follow(FollowSymlinks::No);
    directory(parent)?
        .open_with(name, &options)
        .map(|f| f.into_std())
        .map_err(|e| io(e, Path::new(name)))
}
pub fn create_file(parent: &File, name: &OsStr) -> Result<File> {
    crate::validate_child_name(name)?;
    let mut options = OpenOptions::new();
    options
        .read(true)
        .write(true)
        .create_new(true)
        .follow(FollowSymlinks::No);
    directory(parent)?
        .open_with(name, &options)
        .map(|f| f.into_std())
        .map_err(|e| io(e, Path::new(name)))
}
pub fn create_directory(parent: &File, name: &OsStr) -> Result<File> {
    crate::validate_child_name(name)?;
    let dir = directory(parent)?;
    dir.create_dir(name).map_err(|e| io(e, Path::new(name)))?;
    child_directory(parent, name)
}
pub fn identity(file: &File) -> Result<ObjectIdentity> {
    let mut info = BY_HANDLE_FILE_INFORMATION::default();
    let mut basic = FILE_BASIC_INFO::default();
    if unsafe { GetFileInformationByHandle(handle(file), &mut info) } == 0 {
        return Err(io(
            std::io::Error::last_os_error(),
            Path::new("opened object"),
        ));
    }
    if unsafe {
        GetFileInformationByHandleEx(
            handle(file),
            FileBasicInfo,
            (&mut basic as *mut FILE_BASIC_INFO).cast(),
            std::mem::size_of::<FILE_BASIC_INFO>() as u32,
        )
    } == 0
    {
        return Err(io(
            std::io::Error::last_os_error(),
            Path::new("opened object"),
        ));
    }
    let reparse_tag = if info.dwFileAttributes & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
        let mut tag = FILE_ATTRIBUTE_TAG_INFO::default();
        if unsafe {
            GetFileInformationByHandleEx(
                handle(file),
                FileAttributeTagInfo,
                (&mut tag as *mut FILE_ATTRIBUTE_TAG_INFO).cast(),
                std::mem::size_of::<FILE_ATTRIBUTE_TAG_INFO>() as u32,
            )
        } == 0
        {
            return Err(io(
                std::io::Error::last_os_error(),
                Path::new("opened reparse point"),
            ));
        }
        Some(tag.ReparseTag)
    } else {
        None
    };
    let timestamp = |time: FILETIME| {
        ticks(((time.dwHighDateTime as u64) << 32 | time.dwLowDateTime as u64) as i64)
    };
    Ok(ObjectIdentity {
        device: info.dwVolumeSerialNumber as u64,
        inode: (info.nFileIndexHigh as u64) << 32 | info.nFileIndexLow as u64,
        kind: file_kind(info.dwFileAttributes, reparse_tag),
        size_bytes: (info.nFileSizeHigh as u64) << 32 | info.nFileSizeLow as u64,
        modified: timestamp(info.ftLastWriteTime),
        changed: ticks(basic.ChangeTime),
        created: Some(timestamp(info.ftCreationTime)),
    })
}
const IO_REPARSE_TAG_MOUNT_POINT: u32 = 0xA0000003;
const IO_REPARSE_TAG_SYMLINK: u32 = 0xA000000C;

fn file_kind(attributes: u32, reparse_tag: Option<u32>) -> FileKind {
    if attributes & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
        return match reparse_tag {
            Some(IO_REPARSE_TAG_MOUNT_POINT) | Some(IO_REPARSE_TAG_SYMLINK) => FileKind::Symlink,
            _ => FileKind::Other,
        };
    }
    if attributes & FILE_ATTRIBUTE_DIRECTORY != 0 {
        FileKind::Directory
    } else {
        FileKind::File
    }
}
fn ticks(time: i64) -> Timestamp {
    Timestamp((time as i128 - 116_444_736_000_000_000) * 100)
}
pub fn identity_at(parent: &File, name: &OsStr) -> Result<ObjectIdentity> {
    identity(&open_child(parent, name, FILE_READ_ATTRIBUTES)?)
}
pub fn directory_path(file: &File) -> Result<PathBuf> {
    let required = unsafe {
        GetFinalPathNameByHandleW(handle(file), std::ptr::null_mut(), 0, FILE_NAME_NORMALIZED)
    };
    if required == 0 {
        return Err(io(
            std::io::Error::last_os_error(),
            Path::new("opened directory"),
        ));
    }
    let mut buffer = vec![0; required as usize + 1];
    let length = unsafe {
        GetFinalPathNameByHandleW(
            handle(file),
            buffer.as_mut_ptr(),
            buffer.len() as u32,
            FILE_NAME_NORMALIZED,
        )
    };
    if length == 0 || length as usize >= buffer.len() {
        return Err(io(
            std::io::Error::last_os_error(),
            Path::new("opened directory"),
        ));
    }
    Ok(std::ffi::OsString::from_wide(&buffer[..length as usize]).into())
}
pub fn rename_no_replace(from: &File, name: &OsStr, to: &File, target: &OsStr) -> Result<()> {
    crate::validate_child_name(target)?;
    let file = open_child(from, name, DELETE | FILE_READ_ATTRIBUTES | SYNCHRONIZE)?;
    let units: Vec<_> = target.encode_wide().collect();
    let bytes = std::mem::offset_of!(FILE_RENAME_INFO, FileName) + units.len() * 2;
    // 对齐到结构体要求，缓冲区覆盖变长的 UTF-16 文件名。
    let mut buffer = vec![0usize; bytes.div_ceil(std::mem::size_of::<usize>())];
    let info = buffer.as_mut_ptr().cast::<FILE_RENAME_INFO>();
    unsafe {
        (*info).Anonymous.ReplaceIfExists = false;
        (*info).RootDirectory = handle(to);
        (*info).FileNameLength = (units.len() * 2) as u32;
        std::ptr::copy_nonoverlapping(
            units.as_ptr(),
            std::ptr::addr_of_mut!((*info).FileName).cast(),
            units.len(),
        );
        if SetFileInformationByHandle(handle(&file), FileRenameInfo, info.cast(), bytes as u32) == 0
        {
            return Err(io(std::io::Error::last_os_error(), Path::new(target)));
        }
    }
    Ok(())
}
pub fn entries(parent: &File) -> Result<Vec<std::ffi::OsString>> {
    directory(parent)?
        .entries()
        .map_err(|e| io(e, Path::new("opened directory")))?
        .map(|entry| {
            entry
                .map(|e| e.file_name())
                .map_err(|e| io(e, Path::new("opened directory")))
        })
        .collect()
}
pub fn unlink(parent: &File, name: &OsStr, is_dir: bool) -> Result<()> {
    crate::validate_child_name(name)?;
    let dir = directory(parent)?;
    (if is_dir {
        dir.remove_dir(name)
    } else {
        dir.remove_file_or_symlink(name)
    })
    .map_err(|e| io(e, Path::new(name)))
}
pub fn read_link(parent: &File, name: &OsStr) -> Result<PathBuf> {
    crate::validate_child_name(name)?;
    directory(parent)?
        .read_link_contents(name)
        .map_err(|e| io(e, Path::new(name)))
}
pub fn create_symlink(parent: &File, name: &OsStr, target: &Path) -> Result<()> {
    let is_directory = directory_path(parent)?.join(target).is_dir();
    create_symlink_with_kind(parent, name, target, is_directory)
}
pub fn create_symlink_with_kind(
    parent: &File,
    name: &OsStr,
    target: &Path,
    is_directory: bool,
) -> Result<()> {
    crate::validate_child_name(name)?;
    let _guard = directory_path_guard(parent)?;
    let path = directory_path(parent)?.join(name);
    // 链接内容可以是绝对路径；仅目标目录位置需要保持稳定。
    (if is_directory {
        std::os::windows::fs::symlink_dir(target, &path)
    } else {
        std::os::windows::fs::symlink_file(target, &path)
    })
    .map_err(|e| io(e, Path::new(name)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_symbolic_link_and_mount_point_reparse_tags_are_links() {
        assert_eq!(
            file_kind(FILE_ATTRIBUTE_REPARSE_POINT, Some(IO_REPARSE_TAG_SYMLINK)),
            FileKind::Symlink
        );
        assert_eq!(
            file_kind(
                FILE_ATTRIBUTE_REPARSE_POINT | FILE_ATTRIBUTE_DIRECTORY,
                Some(IO_REPARSE_TAG_MOUNT_POINT)
            ),
            FileKind::Symlink
        );
        assert_eq!(
            file_kind(FILE_ATTRIBUTE_REPARSE_POINT, Some(0x9000001A)),
            FileKind::Other
        );
    }
}
