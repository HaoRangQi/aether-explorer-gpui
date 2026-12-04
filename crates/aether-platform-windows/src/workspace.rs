use aether_core::{AppError, AppErrorKind, Result};
use std::path::{Path, PathBuf};
use windows::{
    Win32::{
        System::Com::CoTaskMemFree,
        UI::{Shell::*, WindowsAndMessaging::SW_SHOWNORMAL},
    },
    core::PCWSTR,
};
pub fn open(path: &Path) -> Result<()> {
    launch(path, None, None)
}
fn launch(path: &Path, verb: Option<&str>, arguments: Option<&str>) -> Result<()> {
    let path = crate::wide::wide(path);
    let verb = verb.map(crate::wide::wide);
    let arguments = arguments.map(crate::wide::wide);
    let value = unsafe {
        ShellExecuteW(
            None,
            verb.as_ref().map_or(PCWSTR::null(), |v| PCWSTR(v.as_ptr())),
            PCWSTR(path.as_ptr()),
            arguments
                .as_ref()
                .map_or(PCWSTR::null(), |v| PCWSTR(v.as_ptr())),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        )
    };
    if value.0 as isize <= 32 {
        Err(AppError::new(
            AppErrorKind::Internal,
            "Windows could not open the selected item",
        ))
    } else {
        Ok(())
    }
}
pub fn reveal(paths: &[PathBuf]) -> Result<()> {
    super::shell::sta(|| {
        for path in paths {
            let pidl = unsafe { ILCreateFromPathW(PCWSTR(crate::wide::wide(path).as_ptr())) };
            if pidl.is_null() {
                return Err(
                    AppError::new(AppErrorKind::NotFound, "Cannot resolve Shell item").at(path),
                );
            }
            let result = unsafe { SHOpenFolderAndSelectItems(pidl, None, 0) };
            unsafe { CoTaskMemFree(Some(pidl.cast())) };
            result.map_err(crate::native_error)?;
        }
        Ok(())
    })
}
pub fn open_with(paths: &[PathBuf], application: &Path) -> Result<()> {
    std::process::Command::new(application)
        .args(paths)
        .spawn()
        .map_err(|e| crate::io_error(e, application))?;
    Ok(())
}
pub fn open_url(url: &str) -> Result<()> {
    let safe = url::Url::parse(url)
        .map_err(|_| AppError::new(AppErrorKind::InvalidPath, "Invalid URL"))?;
    if !matches!(safe.scheme(), "http" | "https" | "mailto" | "ms-settings") {
        return Err(AppError::new(
            AppErrorKind::InvalidPath,
            "URL scheme is not allowed",
        ));
    }
    launch(Path::new(url), None, None)
}
#[derive(Clone, Debug)]
pub struct OpenWithApplication {
    pub name: String,
    pub path: PathBuf,
    pub bundle_id: Option<String>,
    pub is_default: bool,
}
pub fn open_with_options(path: &Path) -> Result<Vec<OpenWithApplication>> {
    let mut buffer = [0u16; 260];
    let length = unsafe {
        FindExecutableW(
            PCWSTR(crate::wide::wide(path).as_ptr()),
            PCWSTR::null(),
            &mut buffer,
        )
    };
    if length.0 as isize <= 32 {
        return Ok(Vec::new());
    }
    let executable = unsafe { crate::wide::path_from_wide(buffer.as_ptr()) };
    Ok(vec![OpenWithApplication {
        name: executable
            .file_stem()
            .unwrap_or_default()
            .to_string_lossy()
            .into(),
        path: executable,
        bundle_id: None,
        is_default: true,
    }])
}
pub fn application_icon(path: &Path) -> Result<Vec<u8>> {
    super::thumbnails::shell_png(path, 48).map(|(data, _, _)| data)
}
pub fn set_default_application(path: &Path, _application: &Path) -> Result<()> {
    // Windows 的默认应用选择由用户和系统管理，不改写 UserChoice 哈希。
    let path = crate::wide::wide(path);
    let info = OPENASINFO {
        pcszFile: PCWSTR(path.as_ptr()),
        pcszClass: PCWSTR::null(),
        oaifInFlags: OAIF_ALLOW_REGISTRATION | OAIF_REGISTER_EXT | OAIF_EXEC,
    };
    unsafe { SHOpenWithDialog(None, &info) }.map_err(crate::native_error)
}
pub fn fonts() -> Result<Vec<String>> {
    use windows_sys::Win32::Graphics::Gdi::*;
    unsafe extern "system" fn enumerate(
        font: *const LOGFONTW,
        _: *const TEXTMETRICW,
        _: u32,
        context: isize,
    ) -> i32 {
        let (Some(font), Some(fonts)) = (unsafe { font.as_ref() }, unsafe {
            (context as *mut std::collections::BTreeSet<String>).as_mut()
        }) else {
            return 0;
        };
        let end = font
            .lfFaceName
            .iter()
            .position(|c| *c == 0)
            .unwrap_or(font.lfFaceName.len());
        let name = String::from_utf16_lossy(&font.lfFaceName[..end]);
        if !name.is_empty() && !name.starts_with('@') {
            fonts.insert(name);
        }
        1
    }
    let dc = unsafe { GetDC(std::ptr::null_mut()) };
    if dc.is_null() {
        return Err(crate::last_error());
    }
    let font = LOGFONTW {
        lfCharSet: DEFAULT_CHARSET,
        ..Default::default()
    };
    let mut fonts = std::collections::BTreeSet::new();
    unsafe {
        EnumFontFamiliesExW(
            dc,
            &font,
            Some(enumerate),
            (&mut fonts as *mut std::collections::BTreeSet<String>) as isize,
            0,
        );
        ReleaseDC(std::ptr::null_mut(), dc);
    }
    Ok(fonts.into_iter().collect())
}
pub fn preferred_languages() -> Result<Vec<String>> {
    let mut name = [0u16; 85];
    let length = unsafe { windows::Win32::Globalization::GetUserDefaultLocaleName(&mut name) };
    if length <= 1 {
        return Err(AppError::internal("Cannot read Windows locale"));
    }
    Ok(vec![String::from_utf16_lossy(&name[..length as usize - 1])])
}
