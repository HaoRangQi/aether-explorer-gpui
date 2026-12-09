//! 宿主拥有的 Finder 服务包安装与移除；服务包本身由签名构建产出。
use aether_core::{AppError, AppErrorKind, Result};
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::process::Command;
#[cfg(any(test, feature = "test-support"))]
use std::sync::Mutex;

pub const SERVICE_BUNDLE_NAME: &str = "Aether Finder Services.service";
pub const SERVICE_BUNDLE_ID: &str = "com.aether.explorer.gpui.finder-service";
const PBS: &str = "/System/Library/CoreServices/pbs";

#[cfg(any(test, feature = "test-support"))]
static TEST_PATHS: Mutex<Option<(PathBuf, PathBuf)>> = Mutex::new(None);

#[cfg(any(test, feature = "test-support"))]
pub fn set_test_paths(source: PathBuf, destination: PathBuf) {
    if let Ok(mut paths) = TEST_PATHS.lock() {
        *paths = Some((source, destination));
    }
}

pub fn bundled_service_path() -> Result<PathBuf> {
    #[cfg(any(test, feature = "test-support"))]
    if let Some((path, _)) = TEST_PATHS.lock().ok().and_then(|paths| paths.clone()) {
        validate_bundle(&path)?;
        return Ok(path);
    }
    let executable = std::env::current_exe().map_err(|error| {
        AppError::new(
            AppErrorKind::Internal,
            format!("Finder service cannot locate the application: {error}"),
        )
    })?;
    let contents = executable.parent().and_then(Path::parent).ok_or_else(|| {
        AppError::new(
            AppErrorKind::Internal,
            "Finder service cannot locate the application bundle",
        )
    })?;
    let path = contents
        .join("Resources/FinderServices")
        .join(SERVICE_BUNDLE_NAME);
    validate_bundle(&path)?;
    Ok(path)
}

pub fn installed_service_path() -> Result<PathBuf> {
    #[cfg(any(test, feature = "test-support"))]
    if let Some((_, path)) = TEST_PATHS.lock().ok().and_then(|paths| paths.clone()) {
        return Ok(path);
    }
    let home = std::env::var_os("HOME").ok_or_else(|| {
        AppError::new(
            AppErrorKind::PermissionDenied,
            "Finder service requires a home directory",
        )
    })?;
    Ok(PathBuf::from(home)
        .join("Library/Services")
        .join(SERVICE_BUNDLE_NAME))
}

pub fn install() -> Result<PathBuf> {
    let source = bundled_service_path()?;
    let destination = installed_service_path()?;
    install_bundle(&source, &destination, true)?;
    Ok(destination)
}

pub fn remove() -> Result<bool> {
    let destination = installed_service_path()?;
    remove_bundle(&destination, true)
}

pub fn is_installed() -> bool {
    installed_service_path()
        .map(|path| validate_bundle(&path).is_ok())
        .unwrap_or(false)
}

pub fn refresh() -> Result<()> {
    match run(PBS, &["-update"]) {
        Ok(()) => Ok(()),
        Err(update) => run(PBS, &["-flush"]).map_err(|flush| {
            AppError::new(
                AppErrorKind::Internal,
                format!(
                    "Finder service refresh failed: {update}; fallback: {}",
                    flush.detail
                ),
            )
        }),
    }
}

pub(crate) fn install_bundle(
    source: &Path,
    destination: &Path,
    refresh_services: bool,
) -> Result<()> {
    validate_bundle(source)?;
    if destination.exists() {
        validate_bundle(destination)?;
    }
    let staging = destination.with_file_name(format!(".{SERVICE_BUNDLE_NAME}.installing"));
    if staging.exists() {
        std::fs::remove_dir_all(&staging).map_err(|error| AppError::from_io(&error, &staging))?;
    }
    if let Some(parent) = destination.parent() {
        std::fs::create_dir_all(parent).map_err(|error| AppError::from_io(&error, parent))?;
    }
    let copied = run("/usr/bin/ditto", &[source.as_os_str(), staging.as_os_str()]);
    if let Err(error) = copied {
        let _ = std::fs::remove_dir_all(&staging);
        return Err(error);
    }
    if let Err(error) = validate_bundle(&staging) {
        let _ = std::fs::remove_dir_all(&staging);
        return Err(error);
    }
    if destination.exists()
        && let Err(error) = std::fs::remove_dir_all(destination)
    {
        let _ = std::fs::remove_dir_all(&staging);
        return Err(AppError::from_io(&error, destination));
    }
    if let Err(error) = std::fs::rename(&staging, destination) {
        let _ = std::fs::remove_dir_all(&staging);
        return Err(AppError::from_io(&error, destination));
    }
    if refresh_services {
        refresh()?;
    }
    Ok(())
}

pub(crate) fn remove_bundle(destination: &Path, refresh_services: bool) -> Result<bool> {
    if !destination.exists() {
        return Ok(false);
    }
    validate_bundle(destination)?;
    std::fs::remove_dir_all(destination).map_err(|error| AppError::from_io(&error, destination))?;
    if refresh_services {
        refresh()?;
    }
    Ok(true)
}

fn run<S: AsRef<OsStr>>(program: &str, arguments: &[S]) -> Result<()> {
    let output = Command::new(program)
        .args(arguments)
        .output()
        .map_err(|error| {
            AppError::new(
                AppErrorKind::Internal,
                format!("Finder service command {program} failed to start: {error}"),
            )
        })?;
    if !output.status.success() {
        return Err(AppError::new(
            AppErrorKind::Internal,
            format!(
                "Finder service command {program} exited {}: {}",
                output.status,
                String::from_utf8_lossy(&output.stderr).trim()
            ),
        ));
    }
    Ok(())
}

fn validate_bundle(path: &Path) -> Result<()> {
    let info = path.join("Contents/Info.plist");
    if !path.is_dir() || !info.is_file() {
        return Err(AppError::new(
            AppErrorKind::NotFound,
            format!("Finder service bundle is missing: {}", path.display()),
        ));
    }
    let identifier = bundle_identifier(&info)?;
    if identifier != SERVICE_BUNDLE_ID {
        return Err(AppError::new(
            AppErrorKind::Conflict,
            format!(
                "Finder service bundle {} has identifier {identifier}; expected {SERVICE_BUNDLE_ID}",
                path.display()
            ),
        )
        .with_code("finder.bundle_conflict"));
    }
    Ok(())
}

fn bundle_identifier(info: &Path) -> Result<String> {
    let output = Command::new("/usr/bin/plutil")
        .args(["-extract", "CFBundleIdentifier", "raw", "-o", "-"])
        .arg(info)
        .output()
        .map_err(|error| {
            AppError::new(
                AppErrorKind::Internal,
                format!("Finder service plist could not be read: {error}"),
            )
        })?;
    if !output.status.success() {
        return Err(AppError::new(
            AppErrorKind::InvalidPath,
            format!(
                "Finder service plist has no CFBundleIdentifier: {}",
                String::from_utf8_lossy(&output.stderr).trim()
            ),
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bundle(root: &Path, identifier: &str, executable: &str) {
        let macos = root.join("Contents/MacOS");
        std::fs::create_dir_all(&macos).unwrap();
        std::fs::write(macos.join(executable), b"#!/bin/sh\nexit 0\n").unwrap();
        std::fs::write(
            root.join("Contents/Info.plist"),
            format!(
                "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
                 <!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \
                 \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n\
                 <plist version=\"1.0\"><dict>\
                 <key>CFBundleIdentifier</key><string>{identifier}</string>\
                 <key>CFBundleExecutable</key><string>{executable}</string>\
                 </dict></plist>"
            ),
        )
        .unwrap();
    }

    #[test]
    fn installs_and_removes_a_matching_bundle() {
        let root = tempfile::tempdir().unwrap();
        let source = root.path().join("source.service");
        let destination = root.path().join("Services/Aether Finder Services.service");
        bundle(&source, SERVICE_BUNDLE_ID, "aether-finder-service");
        install_bundle(&source, &destination, false).unwrap();
        assert!(
            destination
                .join("Contents/MacOS/aether-finder-service")
                .is_file()
        );
        assert!(remove_bundle(&destination, false).unwrap());
        assert!(!destination.exists());
        assert!(!remove_bundle(&destination, false).unwrap());
    }

    #[test]
    fn refuses_to_replace_or_remove_a_foreign_bundle() {
        let root = tempfile::tempdir().unwrap();
        let source = root.path().join("source.service");
        let destination = root.path().join("Services/Aether Finder Services.service");
        bundle(&source, SERVICE_BUNDLE_ID, "aether-finder-service");
        bundle(&destination, "com.example.foreign", "foreign-service");
        let error = install_bundle(&source, &destination, false).unwrap_err();
        assert_eq!(error.kind, AppErrorKind::Conflict);
        assert!(destination.is_dir());
        let error = remove_bundle(&destination, false).unwrap_err();
        assert_eq!(error.kind, AppErrorKind::Conflict);
        assert!(destination.is_dir());
    }
}
