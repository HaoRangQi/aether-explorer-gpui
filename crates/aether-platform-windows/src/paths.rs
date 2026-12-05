use aether_core::{AppError, AppErrorKind, Result};
use std::path::{Path, PathBuf};
use windows::{
    Win32::{
        System::Com::CoTaskMemFree,
        UI::Shell::{
            FOLDERID_LocalAppData, FOLDERID_Profile, KF_FLAG_DEFAULT, SHGetKnownFolderPath,
        },
    },
    core::PWSTR,
};
pub const APP_ID: &str = "com.aether.explorer.gpui";
pub const APP_NAME: &str = "Aether Explorer GPUI";
#[derive(Clone, Debug)]
pub struct AppPaths {
    pub home: PathBuf,
    pub data: PathBuf,
    pub database: PathBuf,
    pub cache: PathBuf,
    pub logs: PathBuf,
}
pub(crate) fn known_folder(id: &windows::core::GUID) -> Result<PathBuf> {
    let value: PWSTR =
        unsafe { SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, None) }.map_err(crate::native_error)?;
    let path = unsafe { crate::wide::path_from_wide(value.0) };
    unsafe { CoTaskMemFree(Some(value.0.cast())) };
    Ok(path)
}
impl AppPaths {
    pub fn discover() -> Result<Self> {
        let home = known_folder(&FOLDERID_Profile)?;
        if let Some(profile) = std::env::var_os("AETHER_GPUI_DATA_DIR") {
            return Self::from_profile(&home, Path::new(&profile));
        }
        Self::from_profile(&home, &known_folder(&FOLDERID_LocalAppData)?.join(APP_ID))
    }
    pub fn from_home(home: &Path) -> Self {
        let data = home.join("AppData/Local").join(APP_ID);
        Self {
            home: home.into(),
            database: data.join("aether.sqlite3"),
            cache: data.join("cache"),
            logs: data.join("logs"),
            data,
        }
    }
    pub fn from_profile(home: &Path, profile: &Path) -> Result<Self> {
        if !profile.is_absolute() {
            return Err(AppError::new(
                AppErrorKind::InvalidPath,
                "AETHER_GPUI_DATA_DIR must be an absolute directory",
            ));
        }
        Ok(Self {
            home: home.into(),
            data: profile.into(),
            database: profile.join("aether.sqlite3"),
            cache: profile.join("cache"),
            logs: profile.join("logs"),
        })
    }
    pub fn ensure(&self) -> Result<()> {
        for path in [&self.data, &self.cache, &self.logs] {
            std::fs::create_dir_all(path).map_err(|e| AppError::from_io(&e, path))?;
        }
        Ok(())
    }
}
