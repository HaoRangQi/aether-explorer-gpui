use aether_core::{AppError, AppErrorKind, Result};
use std::{
    os::unix::{ffi::OsStrExt, fs::PermissionsExt},
    path::{Path, PathBuf},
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

impl AppPaths {
    pub fn discover() -> Result<Self> {
        // Foundation resolves the actual user's home directory. No config or
        // environment-provided HOME is used as a production storage authority.
        let home = objc2_foundation::NSHomeDirectory();
        let url = objc2_foundation::NSURL::fileURLWithPath(&home);
        let bytes =
            unsafe { std::ffi::CStr::from_ptr(url.fileSystemRepresentation().as_ptr()) }.to_bytes();
        if bytes.is_empty() {
            return Err(AppError::new(
                AppErrorKind::Internal,
                "Cannot resolve user home directory",
            ));
        }
        let home = Path::new(std::ffi::OsStr::from_bytes(bytes));
        match std::env::var_os("AETHER_GPUI_DATA_DIR") {
            Some(profile) => Self::from_profile(home, Path::new(&profile)),
            None => Ok(Self::from_home(home)),
        }
    }

    /// Explicit injection for isolated fixtures and portable profiles.
    pub fn from_home(home: &Path) -> Self {
        let data = home.join("Library/Application Support").join(APP_ID);
        Self {
            home: home.to_owned(),
            database: data.join("aether.sqlite3"),
            data,
            cache: home.join("Library/Caches").join(APP_ID),
            logs: home.join("Library/Logs").join(APP_NAME),
        }
    }

    /// Explicit development/test profile. The user's real home remains the
    /// sidebar authority while every persistent app artifact stays in profile.
    pub fn from_profile(home: &Path, profile: &Path) -> Result<Self> {
        if !profile.is_absolute() {
            return Err(AppError::new(
                AppErrorKind::InvalidPath,
                "AETHER_GPUI_DATA_DIR must be an absolute directory",
            ));
        }
        Ok(Self {
            home: home.to_owned(),
            data: profile.to_owned(),
            database: profile.join("aether.sqlite3"),
            cache: profile.join("cache"),
            logs: profile.join("logs"),
        })
    }

    pub fn ensure(&self) -> Result<()> {
        self.ensure_profile()?;
        crate::diagnostics::prepare_logs(self)
    }

    /// 应用数据和缓存是启动必需项；日志不可用时仍可浏览文件。
    pub fn ensure_profile(&self) -> Result<()> {
        for path in [&self.data, &self.cache] {
            std::fs::create_dir_all(path).map_err(|e| super::io_error(e, path))?;
            std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o700))
                .map_err(|e| super::io_error(e, path))?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn explicit_profile_contains_all_persistent_app_paths() {
        let temp = tempfile::tempdir().unwrap();
        let home = Path::new("/Users/fixture-user");
        let paths = AppPaths::from_profile(home, temp.path()).unwrap();
        assert_eq!(paths.home, home);
        assert_eq!(paths.data, temp.path());
        assert_eq!(paths.database, temp.path().join("aether.sqlite3"));
        assert_eq!(paths.cache, temp.path().join("cache"));
        assert_eq!(paths.logs, temp.path().join("logs"));
        paths.ensure().unwrap();
        assert!(paths.cache.is_dir());
        assert_eq!(
            paths.logs.metadata().unwrap().permissions().mode() & 0o777,
            0o700
        );
    }
    #[test]
    fn unavailable_logs_do_not_block_profile_creation() {
        let temp = tempfile::tempdir().unwrap();
        let paths = AppPaths::from_profile(temp.path(), temp.path()).unwrap();
        let other = temp.path().join("not-logs");
        std::fs::create_dir(&other).unwrap();
        let original = other.metadata().unwrap().permissions().mode();
        std::os::unix::fs::symlink(&other, &paths.logs).unwrap();
        paths.ensure_profile().unwrap();
        assert!(paths.cache.is_dir());
        assert!(paths.ensure().is_err());
        assert_eq!(other.metadata().unwrap().permissions().mode(), original);
    }

    #[test]
    fn relative_profile_is_rejected() {
        assert!(AppPaths::from_profile(Path::new("/Users/fixture"), Path::new("profile")).is_err());
    }
}
