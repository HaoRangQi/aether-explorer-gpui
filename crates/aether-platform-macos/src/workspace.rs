use aether_core::{AppError, AppErrorKind, Result};
use objc2::{rc::Retained, runtime::AnyObject};
use objc2_app_kit::{NSFontManager, NSWorkspace};
use objc2_foundation::{NSBundle, NSPoint, NSRect, NSSize, NSString, NSURL};
use std::{
    ffi::{CStr, CString, OsStr},
    os::unix::ffi::OsStrExt,
    path::{Path, PathBuf},
    process::Command,
};

pub(crate) fn file_url(path: &Path) -> Result<Retained<NSURL>> {
    file_url_with_directory(path, path.is_dir())
}

pub(crate) fn file_url_with_directory(path: &Path, is_directory: bool) -> Result<Retained<NSURL>> {
    if !path.is_absolute() {
        return Err(AppError::new(
            AppErrorKind::InvalidPath,
            "An absolute local path is required",
        ));
    }
    let bytes = CString::new(path.as_os_str().as_bytes())
        .map_err(|_| AppError::new(AppErrorKind::InvalidPath, "NUL in path"))?;
    Ok(unsafe {
        NSURL::fileURLWithFileSystemRepresentation_isDirectory_relativeToURL(
            std::ptr::NonNull::new(bytes.as_ptr().cast_mut()).expect("CString is nonnull"),
            is_directory,
            None,
        )
    })
}

pub(crate) fn url_path(url: &NSURL) -> Result<PathBuf> {
    if !url.isFileURL() {
        return Err(AppError::new(
            AppErrorKind::InvalidPath,
            "A local file URL is required",
        ));
    }
    let bytes = unsafe { CStr::from_ptr(url.fileSystemRepresentation().as_ptr()) }.to_bytes();
    Ok(PathBuf::from(OsStr::from_bytes(bytes)))
}

pub(crate) fn run(mut command: Command) -> Result<()> {
    let output = command.output().map_err(|e| {
        AppError::new(
            AppErrorKind::Internal,
            format!("System service could not start: {e}"),
        )
    })?;
    if output.status.success() {
        Ok(())
    } else {
        Err(AppError::new(
            AppErrorKind::Internal,
            format!("System service failed ({})", output.status),
        ))
    }
}

fn validate_paths(paths: &[PathBuf]) -> Result<()> {
    if paths.is_empty() {
        return Err(AppError::new(
            AppErrorKind::InvalidPath,
            "No files selected",
        ));
    }
    for path in paths {
        if !path.is_absolute() {
            return Err(AppError::new(
                AppErrorKind::InvalidPath,
                "An absolute local path is required",
            ));
        }
        std::fs::symlink_metadata(path).map_err(|e| super::io_error(e, path))?;
    }
    Ok(())
}

pub fn open(path: &Path) -> Result<()> {
    validate_paths(&[path.to_owned()])?;
    #[cfg(feature = "test-support")]
    if testing::record_open(path) {
        return Ok(());
    }
    let mut command = Command::new("/usr/bin/open");
    command.arg("--").arg(path);
    run(command)
}

pub fn reveal(paths: &[PathBuf]) -> Result<()> {
    validate_paths(paths)?;
    let mut command = Command::new("/usr/bin/open");
    command.arg("-R").arg("--").args(paths);
    run(command)
}

pub fn open_with(paths: &[PathBuf], application: &Path) -> Result<()> {
    validate_paths(paths)?;
    if !application.is_absolute()
        || !application.is_dir()
        || application.extension() != Some(OsStr::new("app"))
    {
        return Err(AppError::new(
            AppErrorKind::InvalidPath,
            "Choose an installed .app application",
        ));
    }
    #[cfg(feature = "test-support")]
    if testing::record_open_with(paths, application) {
        return Ok(());
    }
    let mut command = Command::new("/usr/bin/open");
    command.arg("-a").arg(application).arg("--").args(paths);
    run(command)
}

pub fn open_url(url: &str) -> Result<()> {
    let parsed = url::Url::parse(url)
        .map_err(|_| AppError::new(AppErrorKind::InvalidPath, "Invalid URL"))?;
    if !matches!(parsed.scheme(), "https" | "http")
        || !parsed.username().is_empty()
        || parsed.password().is_some()
    {
        return Err(AppError::new(
            AppErrorKind::InvalidPath,
            "Only HTTP or HTTPS URLs without credentials may be opened",
        ));
    }
    let mut command = Command::new("/usr/bin/open");
    command.arg("--").arg(parsed.as_str());
    run(command)
}

#[derive(Clone, Debug)]
pub struct OpenWithApplication {
    pub name: String,
    pub path: PathBuf,
    pub bundle_id: Option<String>,
    pub is_default: bool,
}

/// Main-thread AppKit objects stay here; only a bounded PNG crosses to GPUI.
pub fn application_icon(path: &Path) -> Result<Vec<u8>> {
    super::main_thread()?;
    let path = file_url(path)?.path().ok_or_else(|| {
        AppError::new(
            AppErrorKind::InvalidPath,
            "Application path is not representable",
        )
    })?;
    let icon = NSWorkspace::sharedWorkspace().iconForFile(&path);
    let mut rect = NSRect::new(NSPoint::new(0., 0.), NSSize::new(64., 64.));
    let image = unsafe { icon.CGImageForProposedRect_context_hints(&mut rect, None, None) }
        .ok_or_else(|| {
            AppError::new(AppErrorKind::Unsupported, "Application icon is unavailable")
        })?;
    super::thumbnails::encode_png(&image, 64).map(|(png, _, _)| png)
}

/// Call on the main thread. Uses LaunchServices' registered handlers rather
/// than guessing applications from file extensions or scanning /Applications.
pub fn open_with_options(path: &Path) -> Result<Vec<OpenWithApplication>> {
    super::main_thread()?;
    let workspace = NSWorkspace::sharedWorkspace();
    let url = file_url(path)?;
    let default_url = workspace.URLForApplicationToOpenURL(&url);
    let default = default_url.as_ref().and_then(|url| url_path(url).ok());
    let urls = workspace.URLsForApplicationsToOpenURL(&url);
    let mut output = Vec::new();
    let mut seen = std::collections::HashSet::new();
    // Include the exact default first, even if it is absent from the handler list.
    for url in default_url.into_iter().chain(urls) {
        let path = url_path(&url)?;
        let bundle = NSBundle::bundleWithURL(&url);
        let bundle_id = bundle
            .as_ref()
            .and_then(|b| b.bundleIdentifier())
            .map(|s| s.to_string());
        let key = bundle_id
            .clone()
            .unwrap_or_else(|| path.to_string_lossy().into_owned());
        if !seen.insert(key) {
            continue;
        }
        let name = path
            .file_stem()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        let is_default = default.as_ref() == Some(&path);
        output.push(OpenWithApplication {
            name,
            path,
            bundle_id,
            is_default,
        });
    }
    output.sort_by(|a, b| {
        b.is_default
            .cmp(&a.is_default)
            .then_with(|| a.name.cmp(&b.name))
    });
    Ok(output)
}

pub fn set_default_application(path: &Path, application: &Path) -> Result<()> {
    super::main_thread()?;
    let file = file_url(path)?;
    let app = file_url(application)?;
    let bundle = NSBundle::bundleWithURL(&app)
        .and_then(|b| b.bundleIdentifier())
        .ok_or_else(|| {
            AppError::new(
                AppErrorKind::InvalidPath,
                "Application has no bundle identifier",
            )
        })?;
    let path_string = file.path().ok_or_else(|| {
        AppError::new(
            AppErrorKind::InvalidPath,
            "Path cannot be represented by LaunchServices",
        )
    })?;
    #[allow(deprecated)]
    let content_type = NSWorkspace::sharedWorkspace()
        .typeOfFile_error(&path_string)
        .map_err(|_| AppError::new(AppErrorKind::Unsupported, "No registered content type"))?;
    #[link(name = "CoreServices", kind = "framework")]
    unsafe extern "C" {
        fn LSSetDefaultRoleHandlerForContentType(
            content_type: *const AnyObject,
            roles: u32,
            bundle_id: *const AnyObject,
        ) -> i32;
    }
    let status = unsafe {
        LSSetDefaultRoleHandlerForContentType(
            (&*content_type as *const NSString).cast(),
            u32::MAX,
            (&*bundle as *const NSString).cast(),
        )
    };
    if status == 0 {
        Ok(())
    } else {
        Err(AppError::new(
            AppErrorKind::Unsupported,
            format!("LaunchServices rejected default application ({status})"),
        ))
    }
}

pub fn fonts() -> Result<Vec<String>> {
    let marker = super::main_thread()?;
    let families = NSFontManager::sharedFontManager(marker).availableFontFamilies();
    let mut result: Vec<String> = families.iter().map(|s| s.to_string()).collect();
    result.sort();
    result.dedup();
    Ok(result)
}

/// BCP-47 preference order from macOS, independent of this app's chosen theme.
pub fn preferred_languages() -> Result<Vec<String>> {
    let languages = objc2_foundation::NSLocale::preferredLanguages();
    Ok(languages
        .iter()
        .map(|language| language.to_string())
        .collect())
}

/// Capture launches at the operating-system boundary in isolated native UI tests.
#[cfg(feature = "test-support")]
pub mod testing {
    use super::*;
    pub fn is_independent_builtin_display(id: u32) -> bool {
        use objc2_core_graphics::{CGDisplayIsActive, CGDisplayIsBuiltin, CGDisplayIsInMirrorSet};
        CGDisplayIsActive(id) && CGDisplayIsBuiltin(id) && !CGDisplayIsInMirrorSet(id)
    }

    type Launch = (Vec<PathBuf>, PathBuf);
    static OPEN: std::sync::Mutex<Option<Vec<PathBuf>>> = std::sync::Mutex::new(None);
    static OPEN_WITH: std::sync::Mutex<Option<Vec<Launch>>> = std::sync::Mutex::new(None);

    pub fn capture_open() {
        *OPEN.lock().expect("open capture") = Some(Vec::new());
    }
    pub fn open_launches() -> Vec<PathBuf> {
        OPEN.lock()
            .expect("open capture")
            .clone()
            .unwrap_or_default()
    }
    pub fn stop_open_capture() {
        *OPEN.lock().expect("open capture") = None;
    }
    pub(super) fn record_open(path: &Path) -> bool {
        let mut capture = OPEN.lock().expect("open capture");
        if let Some(launches) = capture.as_mut() {
            launches.push(path.to_owned());
            true
        } else {
            false
        }
    }

    pub fn capture_open_with() {
        *OPEN_WITH.lock().expect("open-with capture") = Some(Vec::new());
    }
    pub fn open_with_launches() -> Vec<Launch> {
        OPEN_WITH
            .lock()
            .expect("open-with capture")
            .clone()
            .unwrap_or_default()
    }
    pub fn stop_open_with_capture() {
        *OPEN_WITH.lock().expect("open-with capture") = None;
    }
    pub(super) fn record_open_with(paths: &[PathBuf], application: &Path) -> bool {
        let mut capture = OPEN_WITH.lock().expect("open-with capture");
        if let Some(launches) = capture.as_mut() {
            launches.push((paths.to_vec(), application.to_owned()));
            true
        } else {
            false
        }
    }
}
