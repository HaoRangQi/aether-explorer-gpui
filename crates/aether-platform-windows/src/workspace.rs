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

/// 打开 Windows Shell 的真实回收站虚拟文件夹，而不是把它伪装成本地目录。
pub fn open_recycle_bin() -> Result<()> {
    super::shell::sta(|| {
        let pidl = unsafe { SHGetKnownFolderIDList(&FOLDERID_RecycleBinFolder, 0, None) }
            .map_err(crate::native_error)?;
        let mut execute = SHELLEXECUTEINFOW {
            cbSize: std::mem::size_of::<SHELLEXECUTEINFOW>() as u32,
            fMask: SEE_MASK_IDLIST | SEE_MASK_NOASYNC | SEE_MASK_FLAG_NO_UI,
            lpVerb: windows::core::w!("open"),
            lpIDList: pidl.cast(),
            nShow: SW_SHOWNORMAL.0,
            ..Default::default()
        };
        let result = unsafe { ShellExecuteExW(&mut execute) };
        unsafe { CoTaskMemFree(Some(pidl.cast())) };
        result.map_err(crate::native_error)
    })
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
fn validated_url(url: &str) -> Result<url::Url> {
    let safe = url::Url::parse(url)
        .map_err(|_| AppError::new(AppErrorKind::InvalidPath, "Invalid URL"))?;
    if !matches!(safe.scheme(), "http" | "https" | "mailto" | "ms-settings")
        || matches!(safe.scheme(), "http" | "https")
            && (!safe.username().is_empty() || safe.password().is_some())
    {
        return Err(AppError::new(
            AppErrorKind::InvalidPath,
            "URL scheme or credentials are not allowed",
        ));
    }
    Ok(safe)
}
pub fn open_url(url: &str) -> Result<()> {
    let safe = validated_url(url)?;
    launch(Path::new(safe.as_str()), None, None)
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
pub fn set_default_application(path: &Path, application: &Path) -> Result<()> {
    // Windows 的默认应用选择由用户和系统管理，不改写 UserChoice 哈希。
    let wide_path = crate::wide::wide(path);
    let info = OPENASINFO {
        pcszFile: PCWSTR(wide_path.as_ptr()),
        pcszClass: PCWSTR::null(),
        oaifInFlags: OAIF_ALLOW_REGISTRATION | OAIF_REGISTER_EXT | OAIF_EXEC,
    };
    unsafe { SHOpenWithDialog(None, &info) }.map_err(crate::native_error)?;
    let requested = aether_core::ObjectIdentity::read_follow(application)?;
    let default = open_with_options(path)?
        .into_iter()
        .find(|option| option.is_default)
        .ok_or_else(|| {
            AppError::new(
                AppErrorKind::Unsupported,
                "Windows did not confirm a default application for this file",
            )
            .at(path)
        })?;
    if aether_core::ObjectIdentity::read_follow(&default.path)?.same_object(&requested) {
        Ok(())
    } else {
        Err(AppError::new(
            AppErrorKind::Unsupported,
            "Windows did not set the requested application as default; check Default apps in Windows Settings",
        )
        .at(path))
    }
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

#[cfg(test)]
mod tests {
    use super::validated_url;

    #[test]
    fn only_supported_urls_without_http_credentials_are_accepted() {
        assert!(validated_url("https://example.com/path").is_ok());
        assert!(validated_url("ms-settings:privacy-broadfilesystemaccess").is_ok());
        assert!(validated_url("https://user:secret@example.com/").is_err());
        assert!(validated_url("file:///C:/secret.txt").is_err());
    }
}
