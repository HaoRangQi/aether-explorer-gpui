//! Explorer 文件剪贴板：CF_HDROP、Preferred DropEffect 和内部剪切授权。
use aether_core::{
    AppError, AppErrorKind, ObjectIdentity, Result,
    platform::{ClipboardSnapshot, TransferIntent},
};
use std::{os::windows::ffi::OsStringExt, path::PathBuf};
use windows::{
    Win32::{
        Foundation::{HANDLE, HGLOBAL},
        System::{
            DataExchange::*,
            Memory::*,
            Ole::{CF_HDROP, CF_UNICODETEXT},
        },
        UI::{
            Input::KeyboardAndMouse::GetActiveWindow,
            Shell::{DROPFILES, DragQueryFileW, HDROP},
        },
    },
    core::w,
};
struct Guard;
impl Drop for Guard {
    fn drop(&mut self) {
        let _ = unsafe { CloseClipboard() };
    }
}
fn open() -> Result<Guard> {
    unsafe { OpenClipboard(Some(GetActiveWindow())) }.map_err(crate::native_error)?;
    Ok(Guard)
}
fn changed() -> AppError {
    AppError::new(
        AppErrorKind::SourceChanged,
        "Clipboard contents or cut sources changed",
    )
}
fn put(format: u32, bytes: &[u8]) -> Result<()> {
    unsafe {
        let memory = GlobalAlloc(GMEM_MOVEABLE, bytes.len()).map_err(crate::native_error)?;
        let pointer = GlobalLock(memory);
        if pointer.is_null() {
            let _ = windows::Win32::Foundation::GlobalFree(Some(memory));
            return Err(AppError::internal("Cannot lock clipboard memory"));
        }
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), pointer.cast(), bytes.len());
        let _ = GlobalUnlock(memory);
        if let Err(error) = SetClipboardData(format, Some(HANDLE(memory.0))) {
            let _ = windows::Win32::Foundation::GlobalFree(Some(memory));
            return Err(crate::native_error(error));
        }
        Ok(())
    }
}
#[derive(Clone)]
struct Cut {
    count: i64,
    token: String,
    files: Vec<(PathBuf, ObjectIdentity)>,
}
#[derive(Default)]
pub struct FileClipboard {
    cut: Option<Cut>,
}
impl FileClipboard {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn named(_name: impl Into<String>) -> Self {
        Self::new()
    }
    pub fn write_files(
        &mut self,
        paths: &[PathBuf],
        intent: TransferIntent,
    ) -> Result<ClipboardSnapshot> {
        if paths.is_empty() || paths.len() > 10_000 || paths.iter().any(|p| !p.is_absolute()) {
            return Err(AppError::new(
                AppErrorKind::InvalidPath,
                "Select absolute local file paths",
            ));
        }
        let files = paths
            .iter()
            .map(|path| ObjectIdentity::read(path).map(|id| (path.clone(), id)))
            .collect::<Result<Vec<_>>>()?;
        let header = DROPFILES {
            pFiles: std::mem::size_of::<DROPFILES>() as u32,
            fWide: true.into(),
            ..Default::default()
        };
        let mut bytes = unsafe {
            std::slice::from_raw_parts(
                (&header as *const DROPFILES).cast::<u8>(),
                std::mem::size_of::<DROPFILES>(),
            )
        }
        .to_vec();
        for path in paths {
            for unit in crate::wide::wide(path) {
                bytes.extend_from_slice(&unit.to_le_bytes());
            }
        }
        bytes.extend_from_slice(&[0, 0]);
        let _guard = open()?;
        unsafe { EmptyClipboard() }.map_err(crate::native_error)?;
        self.cut = None;
        put(CF_HDROP.0 as u32, &bytes)?;
        let format = unsafe { RegisterClipboardFormatW(w!("Preferred DropEffect")) };
        put(
            format,
            &(if intent == TransferIntent::Cut {
                2u32
            } else {
                1u32
            })
            .to_le_bytes(),
        )?;
        let count = unsafe { GetClipboardSequenceNumber() } as i64;
        let token = (intent == TransferIntent::Cut).then(|| uuid::Uuid::new_v4().to_string());
        if let Some(token) = &token {
            self.cut = Some(Cut {
                count,
                token: token.clone(),
                files,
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
        let _guard = open()?;
        let count = unsafe { GetClipboardSequenceNumber() } as i64;
        if self.cut.as_ref().is_some_and(|cut| cut.count != count) {
            self.cut = None;
        }
        if unsafe { IsClipboardFormatAvailable(CF_HDROP.0 as u32) }.is_err() {
            return Ok(None);
        }
        let data = unsafe { GetClipboardData(CF_HDROP.0 as u32) }.map_err(crate::native_error)?;
        let drop = HDROP(data.0);
        let length = unsafe { DragQueryFileW(drop, u32::MAX, None) };
        if length > 10_000 {
            return Err(AppError::new(
                AppErrorKind::ResourceLimit,
                "Too many clipboard files",
            ));
        }
        let mut paths = Vec::new();
        for index in 0..length {
            let len = unsafe { DragQueryFileW(drop, index, None) };
            if len > 32768 {
                return Err(AppError::new(
                    AppErrorKind::ResourceLimit,
                    "Clipboard path too long",
                ));
            }
            let mut value = vec![0u16; len as usize + 1];
            unsafe { DragQueryFileW(drop, index, Some(&mut value)) };
            let path = PathBuf::from(std::ffi::OsString::from_wide(&value[..len as usize]));
            if path.is_absolute() {
                paths.push(path);
            }
        }
        if paths.is_empty() {
            return Ok(None);
        }
        let cut = self
            .cut
            .as_ref()
            .filter(|c| c.files.iter().map(|(p, _)| p).eq(paths.iter()));
        Ok(Some(ClipboardSnapshot {
            paths,
            intent: if cut.is_some() {
                TransferIntent::Cut
            } else {
                TransferIntent::Copy
            },
            change_count: count,
            internal_token: cut.map(|c| c.token.clone()),
        }))
    }
    pub fn validate_snapshot(&self, snapshot: &ClipboardSnapshot) -> Result<()> {
        if unsafe { GetClipboardSequenceNumber() } as i64 != snapshot.change_count {
            return Err(changed());
        }
        if snapshot.intent == TransferIntent::Cut {
            let cut = self
                .cut
                .as_ref()
                .filter(|c| {
                    Some(&c.token) == snapshot.internal_token.as_ref()
                        && c.count == snapshot.change_count
                        && c.files.iter().map(|(p, _)| p).eq(snapshot.paths.iter())
                })
                .ok_or_else(changed)?;
            for (path, expected) in &cut.files {
                if ObjectIdentity::read(path)? != *expected {
                    return Err(changed());
                }
            }
        }
        Ok(())
    }
    pub fn consume_moved(&mut self, snapshot: &ClipboardSnapshot, moved: &[PathBuf]) -> Result<()> {
        if unsafe { GetClipboardSequenceNumber() } as i64 != snapshot.change_count {
            self.cut = None;
            return Ok(());
        }
        if snapshot.intent != TransferIntent::Cut
            || self.cut.as_ref().map(|c| c.token.as_str()) != snapshot.internal_token.as_deref()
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
            let _guard = open()?;
            unsafe { EmptyClipboard() }.map_err(crate::native_error)?;
            self.cut = None;
        } else {
            self.write_files(&remaining, TransferIntent::Cut)?;
        }
        Ok(())
    }
    pub fn read_text(&self) -> Result<Option<String>> {
        read_text()
    }
    pub fn write_text(&mut self, value: &str) -> Result<()> {
        write_text(value)?;
        self.cut = None;
        Ok(())
    }
}
pub fn write_text(value: &str) -> Result<()> {
    let bytes: Vec<_> = value
        .encode_utf16()
        .chain(Some(0))
        .flat_map(u16::to_le_bytes)
        .collect();
    let _guard = open()?;
    unsafe { EmptyClipboard() }.map_err(crate::native_error)?;
    put(CF_UNICODETEXT.0 as u32, &bytes)
}
pub fn read_text() -> Result<Option<String>> {
    let _guard = open()?;
    if unsafe { IsClipboardFormatAvailable(CF_UNICODETEXT.0 as u32) }.is_err() {
        return Ok(None);
    }
    let data = unsafe { GetClipboardData(CF_UNICODETEXT.0 as u32) }.map_err(crate::native_error)?;
    let memory = HGLOBAL(data.0);
    let length = unsafe { GlobalSize(memory) };
    if length > 32 * 1024 * 1024 {
        return Err(AppError::new(
            AppErrorKind::ResourceLimit,
            "Clipboard text too large",
        ));
    }
    let pointer = unsafe { GlobalLock(memory) };
    if pointer.is_null() {
        return Err(AppError::internal("Cannot read clipboard"));
    }
    let units = unsafe { std::slice::from_raw_parts(pointer.cast::<u16>(), length / 2) };
    let end = units.iter().position(|u| *u == 0).unwrap_or(units.len());
    let text = String::from_utf16_lossy(&units[..end]);
    let _ = unsafe { GlobalUnlock(memory) };
    Ok(Some(text))
}
