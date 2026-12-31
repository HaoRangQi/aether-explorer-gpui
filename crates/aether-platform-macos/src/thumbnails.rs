//! Quick Look generates thumbnails outside the UI thread. Only bounded PNG
//! paths cross back to GPUI; no NSImage or native view crosses thread ownership.
use aether_core::{AppError, AppErrorKind, Result};
use block2::RcBlock;
use objc2::{
    msg_send,
    rc::{Allocated, Retained},
    runtime::{AnyClass, AnyObject},
};
use objc2_core_graphics::{
    CGBitmapContextCreate, CGBitmapContextCreateImage, CGColorSpace, CGContext, CGImage,
};
use objc2_foundation::{NSMutableData, NSPoint, NSRect, NSSize, NSString};
use std::{
    collections::hash_map::DefaultHasher,
    ffi::c_void,
    fs,
    hash::{Hash, Hasher},
    io::{Cursor, Read, Write},
    os::unix::fs::{MetadataExt, PermissionsExt},
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
        mpsc,
    },
    time::Duration,
};

#[link(name = "QuickLookThumbnailing", kind = "framework")]
unsafe extern "C" {}
#[link(name = "ImageIO", kind = "framework")]
unsafe extern "C" {
    fn CGImageDestinationCreateWithData(
        data: *const AnyObject,
        kind: *const NSString,
        count: usize,
        options: *const c_void,
    ) -> *const c_void;
    fn CGImageDestinationAddImage(
        destination: *const c_void,
        image: *const CGImage,
        properties: *const c_void,
    );
    fn CGImageDestinationFinalize(destination: *const c_void) -> bool;
}
#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    fn CFRelease(value: *const c_void);
}

const MAX_JOBS: usize = 4;
const MAX_CACHE_FILES: usize = 512;
const MAX_CACHE_BYTES: u64 = 128 * 1024 * 1024;
const MAX_DOWNLOAD: u64 = 20 * 1024 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThumbnailKind {
    Icon,
    Preview,
    Wallpaper,
}
#[derive(Clone, Debug)]
pub struct Thumbnail {
    pub path: PathBuf,
    pub width: u32,
    pub height: u32,
    pub kind: ThumbnailKind,
}
#[derive(Clone)]
pub struct ThumbnailService(Arc<Service>);
struct Service {
    cache: PathBuf,
    active: Arc<AtomicUsize>,
    writes: Mutex<()>,
}
struct Permit(Arc<AtomicUsize>);
impl Drop for Permit {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::Release);
    }
}

impl ThumbnailService {
    pub fn new(cache_dir: PathBuf) -> Result<Self> {
        if !cache_dir.is_absolute() {
            return Err(invalid("Thumbnail cache requires an absolute directory"));
        }
        fs::create_dir_all(&cache_dir).map_err(|e| super::io_error(e, &cache_dir))?;
        fs::set_permissions(&cache_dir, fs::Permissions::from_mode(0o700))
            .map_err(|e| super::io_error(e, &cache_dir))?;
        Ok(Self(Arc::new(Service {
            cache: cache_dir,
            active: Arc::new(AtomicUsize::new(0)),
            writes: Mutex::new(()),
        })))
    }

    /// Removes this service's completed disposable images. In-flight private
    /// temporary files and unrelated cache entries are left with their owners.
    pub fn clear_cache(&self) -> Result<usize> {
        let _lock =
            self.0.writes.lock().map_err(|_| {
                AppError::new(AppErrorKind::Internal, "Thumbnail cache lock failed")
            })?;
        let entries = fs::read_dir(&self.0.cache).map_err(|e| super::io_error(e, &self.0.cache))?;
        let mut removed = 0;
        for entry in entries {
            let entry = entry.map_err(|e| super::io_error(e, &self.0.cache))?;
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if (name.starts_with("thumb-") || name.starts_with("wall-"))
                && name.ends_with(".png")
                && entry
                    .file_type()
                    .map_err(|e| super::io_error(e, &entry.path()))?
                    .is_file()
            {
                fs::remove_file(entry.path()).map_err(|e| super::io_error(e, &entry.path()))?;
                removed += 1;
            }
        }
        Ok(removed)
    }

    /// Blocking worker API. Call through the application's four-slot image
    /// scheduler; Busy means all native slots are occupied and is retryable.
    /// Sizes are physical pixels (32..=512), including the display scale.
    pub fn thumbnail(&self, path: &Path, pixel_size: u32) -> Result<Thumbnail> {
        if !(32..=512).contains(&pixel_size) {
            return Err(invalid("Thumbnail size must be 32–512 pixels"));
        }
        let key = identity_key(path, pixel_size, 0)?;
        // 缓存路径保留原生结果类型，不能根据源文件是否为目录猜测。
        for kind in [ThumbnailKind::Preview, ThumbnailKind::Icon] {
            let output = self.0.cache.join(format!("thumb-{key:016x}-{kind:?}.png"));
            if let Some(cached) = cached(&output, pixel_size, kind) {
                return Ok(cached);
            }
        }
        let permit = self.permit()?;
        let (bytes, width, height, generated_kind) = generate(path, pixel_size, permit)?;
        if identity_key(path, pixel_size, 0)? != key {
            return Err(AppError::new(
                AppErrorKind::SourceChanged,
                "File changed while generating its thumbnail",
            ));
        }
        let output = self
            .0
            .cache
            .join(format!("thumb-{key:016x}-{generated_kind:?}.png"));
        self.persist(&output, &bytes)?;
        Ok(Thumbnail {
            path: output,
            width,
            height,
            kind: generated_kind,
        })
    }

    /// Prepares local/file URLs or a user-chosen HTTP(S) wallpaper. Network
    /// bodies stop at 20 MiB; Quick Look renders at most a 2048-pixel edge before
    /// the optional blur. It never decodes the original image in this process.
    pub fn wallpaper(&self, source: &str, blur: u32) -> Result<Thumbnail> {
        if blur > 100 {
            return Err(invalid("Wallpaper blur must be 0–100"));
        }
        let permit = self.permit()?;
        let url = url::Url::parse(source).ok();
        let mut download = None;
        let path = match url.as_ref().map(url::Url::scheme) {
            Some("http" | "https") => {
                let url = url.as_ref().expect("parsed URL");
                if !url.username().is_empty() || url.password().is_some() {
                    return Err(invalid("Wallpaper URLs cannot contain credentials"));
                }
                let client = reqwest::blocking::Client::builder()
                    .timeout(Duration::from_secs(20))
                    .redirect(reqwest::redirect::Policy::limited(3))
                    .build()
                    .map_err(|_| {
                        AppError::new(
                            AppErrorKind::Network,
                            "Cannot initialize wallpaper download",
                        )
                    })?;
                let response = client.get(url.clone()).send().map_err(|_| {
                    AppError::new(AppErrorKind::Network, "Wallpaper download failed")
                })?;
                if !response.status().is_success() {
                    return Err(AppError::new(
                        AppErrorKind::Network,
                        "Wallpaper server returned an error",
                    ));
                }
                if response.content_length().is_some_and(|n| n > MAX_DOWNLOAD) {
                    return Err(limit("Wallpaper exceeds 20 MiB"));
                }
                let suffix = match response
                    .headers()
                    .get(reqwest::header::CONTENT_TYPE)
                    .and_then(|v| v.to_str().ok())
                    .unwrap_or("")
                    .split(';')
                    .next()
                    .unwrap_or("")
                {
                    "image/png" => ".png",
                    "image/jpeg" => ".jpg",
                    "image/webp" => ".webp",
                    "image/gif" => ".gif",
                    "image/heic" => ".heic",
                    "image/avif" => ".avif",
                    _ => {
                        return Err(invalid(
                            "Wallpaper response must have a supported image content type",
                        ));
                    }
                };
                let mut file = tempfile::Builder::new()
                    .prefix("wallpaper-")
                    .suffix(suffix)
                    .tempfile_in(&self.0.cache)
                    .map_err(|e| super::io_error(e, &self.0.cache))?;
                let count = std::io::copy(&mut response.take(MAX_DOWNLOAD + 1), &mut file)
                    .map_err(|_| {
                        AppError::new(AppErrorKind::Network, "Wallpaper download was interrupted")
                    })?;
                if count > MAX_DOWNLOAD {
                    return Err(limit("Wallpaper exceeds 20 MiB"));
                }
                let path = file.path().to_owned();
                download = Some(file);
                path
            }
            Some("file") => url
                .as_ref()
                .expect("parsed URL")
                .to_file_path()
                .map_err(|_| invalid("Invalid local wallpaper URL"))?,
            Some(_) => return Err(invalid("Wallpaper requires a local path or HTTP(S) URL")),
            None => PathBuf::from(source),
        };
        let key = identity_key(&path, 2048, blur)?;
        let output = self.0.cache.join(format!("wall-{key:016x}.png"));
        if let Some(cached) = cached(&output, 2048, ThumbnailKind::Wallpaper) {
            return Ok(cached);
        }
        let (mut bytes, width, height, kind) = match generate(&path, 2048, permit.clone()) {
            Ok(result) if result.3 != ThumbnailKind::Icon => result,
            Ok(_) => direct_wallpaper(&path, 2048).map_err(|_| {
                AppError::new(
                    AppErrorKind::InvalidPath,
                    "Wallpaper Quick Look returned an icon instead of an image",
                )
                .with_code("wallpaper.decode_failed")
            })?,
            Err(quick_look_error) => direct_wallpaper(&path, 2048).map_err(|_| {
                AppError::new(
                    AppErrorKind::InvalidPath,
                    format!("Wallpaper could not be decoded: {quick_look_error}"),
                )
                .with_code("wallpaper.decode_failed")
            })?,
        };
        if kind == ThumbnailKind::Icon {
            return Err(invalid("Wallpaper could not be decoded as an image"));
        }
        if blur > 0 {
            let image = image::load_from_memory_with_format(&bytes, image::ImageFormat::Png)
                .map_err(|_| invalid("Generated wallpaper PNG could not be decoded"))?
                .to_rgba8();
            let blurred = image::imageops::fast_blur(&image, blur as f32);
            bytes.clear();
            image::DynamicImage::ImageRgba8(blurred)
                .write_to(
                    &mut std::io::Cursor::new(&mut bytes),
                    image::ImageFormat::Png,
                )
                .map_err(|_| invalid("Wallpaper PNG could not be encoded"))?;
        }
        if identity_key(&path, 2048, blur)? != key {
            return Err(AppError::new(
                AppErrorKind::SourceChanged,
                "Wallpaper changed while rendering",
            ));
        }
        self.persist(&output, &bytes)?;
        drop(download);
        Ok(Thumbnail {
            path: output,
            width,
            height,
            kind: ThumbnailKind::Wallpaper,
        })
    }

    fn permit(&self) -> Result<Arc<Permit>> {
        self.0
            .active
            .try_update(Ordering::Acquire, Ordering::Relaxed, |n| {
                (n < MAX_JOBS).then_some(n + 1)
            })
            .map(|_| Arc::new(Permit(self.0.active.clone())))
            .map_err(|_| {
                AppError::new(AppErrorKind::Busy, "Four thumbnail jobs are already active")
            })
    }
    fn persist(&self, output: &Path, bytes: &[u8]) -> Result<()> {
        let _lock =
            self.0.writes.lock().map_err(|_| {
                AppError::new(AppErrorKind::Internal, "Thumbnail cache lock failed")
            })?;
        let mut temp = tempfile::NamedTempFile::new_in(&self.0.cache)
            .map_err(|e| super::io_error(e, &self.0.cache))?;
        temp.write_all(bytes)
            .map_err(|e| super::io_error(e, output))?;
        temp.persist(output)
            .map_err(|e| super::io_error(e.error, output))?;
        // Cache files are disposable; active UI images already own their decoded
        // pixels. Keep disk usage bounded across navigation and application runs.
        let mut files: Vec<_> = fs::read_dir(&self.0.cache)
            .map_err(|e| super::io_error(e, &self.0.cache))?
            .filter_map(|e| e.ok())
            .filter_map(|e| {
                let name = e.file_name();
                let name = name.to_string_lossy();
                if !(name.starts_with("thumb-") || name.starts_with("wall-"))
                    || !name.ends_with(".png")
                {
                    return None;
                }
                let metadata = e.metadata().ok()?;
                metadata
                    .is_file()
                    .then_some((e.path(), metadata.len(), metadata.modified().ok()))
            })
            .collect();
        files.sort_by_key(|(_, _, modified)| *modified);
        let mut count = files.len();
        let mut total: u64 = files.iter().map(|(_, size, _)| size).sum();
        for (path, size, _) in files {
            if count <= MAX_CACHE_FILES && total <= MAX_CACHE_BYTES {
                break;
            }
            if path != output && fs::remove_file(path).is_ok() {
                count -= 1;
                total = total.saturating_sub(size);
            }
        }
        Ok(())
    }
}

/// Decode a local raster image when Quick Look declines a perfectly valid file.
/// The result is immediately bounded to the same PNG cache contract used by the
/// glass renderer; the original file never crosses into the UI thread.
fn direct_wallpaper(path: &Path, max_edge: u32) -> Result<(Vec<u8>, u32, u32, ThumbnailKind)> {
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(8192);
    limits.max_image_height = Some(8192);
    limits.max_alloc = Some(128 * 1024 * 1024);
    let reader = image::ImageReader::open(path)
        .map_err(|_| invalid("Cannot open wallpaper image"))?
        .with_guessed_format()
        .map_err(|_| invalid("Unknown wallpaper image format"))?;
    let mut reader = reader;
    reader.limits(limits);
    let image = reader
        .decode()
        .map_err(|_| invalid("Cannot decode wallpaper image"))?
        .thumbnail(max_edge, max_edge);
    let (width, height) = (image.width(), image.height());
    let mut bytes = Cursor::new(Vec::new());
    image
        .write_to(&mut bytes, image::ImageFormat::Png)
        .map_err(|_| invalid("Cannot encode wallpaper image"))?;
    Ok((bytes.into_inner(), width, height, ThumbnailKind::Wallpaper))
}

fn invalid(detail: &str) -> AppError {
    AppError::new(AppErrorKind::InvalidPath, detail)
}
fn limit(detail: &str) -> AppError {
    AppError::new(AppErrorKind::ResourceLimit, detail)
}
fn identity_key(path: &Path, size: u32, blur: u32) -> Result<u64> {
    if !path.is_absolute() {
        return Err(invalid("An absolute thumbnail source is required"));
    }
    let metadata = fs::metadata(path).map_err(|e| super::io_error(e, path))?;
    if !metadata.is_file() && !metadata.is_dir() {
        return Err(invalid(
            "Thumbnail source must be a regular file or directory",
        ));
    }
    let mut state = DefaultHasher::new();
    ("ql-v1", path, size, blur).hash(&mut state);
    let mut identity = |m: &fs::Metadata| {
        (
            m.dev(),
            m.ino(),
            m.len(),
            m.mtime(),
            m.mtime_nsec(),
            m.ctime(),
            m.ctime_nsec(),
        )
            .hash(&mut state)
    };
    identity(&metadata);
    if path
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("app"))
    {
        for child in ["Contents/Info.plist", "Contents/Resources"] {
            if let Ok(metadata) = fs::metadata(path.join(child)) {
                identity(&metadata);
            }
        }
    }
    Ok(state.finish())
}
fn cached(path: &Path, max_size: u32, kind: ThumbnailKind) -> Option<Thumbnail> {
    let metadata = fs::symlink_metadata(path).ok()?;
    if !metadata.is_file() || metadata.len() > 20 * 1024 * 1024 {
        return None;
    }
    let mut header = [0u8; 24];
    fs::File::open(path).ok()?.read_exact(&mut header).ok()?;
    if &header[..8] != b"\x89PNG\r\n\x1a\n" || &header[12..16] != b"IHDR" {
        return None;
    }
    let width = u32::from_be_bytes(header[16..20].try_into().ok()?);
    let height = u32::from_be_bytes(header[20..24].try_into().ok()?);
    if width == 0 || height == 0 || width > max_size || height > max_size {
        return None;
    }
    Some(Thumbnail {
        path: path.to_owned(),
        width,
        height,
        kind,
    })
}

fn generate(
    path: &Path,
    pixel_size: u32,
    permit: Arc<Permit>,
) -> Result<(Vec<u8>, u32, u32, ThumbnailKind)> {
    objc2::rc::autoreleasepool(|_| {
        let class = AnyClass::get(c"QLThumbnailGenerationRequest").ok_or_else(|| {
            AppError::new(
                AppErrorKind::Unsupported,
                "Quick Look thumbnailing unavailable",
            )
        })?;
        let url = super::workspace::file_url(path)?;
        let allocated: Allocated<AnyObject> = unsafe { msg_send![class, alloc] };
        let size = NSSize::new(pixel_size as f64, pixel_size as f64);
        let request: Retained<AnyObject> = unsafe {
            msg_send![allocated, initWithFileAtURL:&*url, size:size, scale:1.0f64, representationTypes:usize::MAX]
        };
        let class = AnyClass::get(c"QLThumbnailGenerator").ok_or_else(|| {
            AppError::new(
                AppErrorKind::Unsupported,
                "Quick Look thumbnail generator unavailable",
            )
        })?;
        let generator: Retained<AnyObject> = unsafe { msg_send![class, sharedGenerator] };
        let (sender, receiver) = mpsc::sync_channel(1);
        let completion = RcBlock::new(
            move |representation: *mut AnyObject, _error: *mut AnyObject| {
                // Cancellation is asynchronous. Retain the native job's slot
                // until the callback itself finishes, including after timeout.
                let _permit = &permit;
                let result = unsafe { representation.as_ref() }
                    .ok_or_else(|| {
                        AppError::new(
                            AppErrorKind::Unsupported,
                            "Quick Look could not generate this thumbnail",
                        )
                    })
                    .and_then(|representation| {
                        let image: *const CGImage = unsafe { msg_send![representation, CGImage] };
                        let image = unsafe { image.as_ref() }
                            .ok_or_else(|| invalid("Quick Look returned an empty image"))?;
                        let representation_type: isize = unsafe { msg_send![representation, type] };
                        let (png, width, height) = encode_png(image, pixel_size)?;
                        Ok((
                            png,
                            width,
                            height,
                            if representation_type == 0 {
                                ThumbnailKind::Icon
                            } else {
                                ThumbnailKind::Preview
                            },
                        ))
                    });
                let _ = sender.send(result);
            },
        );
        unsafe {
            let _: () = msg_send![&*generator, generateBestRepresentationForRequest:&*request, completionHandler:&*completion];
        }
        match receiver.recv_timeout(Duration::from_secs(15)) {
            Ok(result) => result,
            Err(_) => {
                unsafe {
                    let _: () = msg_send![&*generator, cancelRequest:&*request];
                }
                Err(AppError::new(
                    AppErrorKind::Busy,
                    "Thumbnail generation timed out",
                ))
            }
        }
    })
}

pub(crate) fn encode_png(image: &CGImage, max_size: u32) -> Result<(Vec<u8>, u32, u32)> {
    let (width, height) = (CGImage::width(Some(image)), CGImage::height(Some(image)));
    if width == 0 || height == 0 || width > 8192 || height > 8192 {
        return Err(limit("Native thumbnail dimensions exceed the image budget"));
    }
    let scale = (max_size as f64 / width.max(height) as f64).min(1.0);
    let (width, height) = (
        (width as f64 * scale).round().max(1.0) as usize,
        (height as f64 * scale).round().max(1.0) as usize,
    );
    let colors = CGColorSpace::new_device_rgb()
        .ok_or_else(|| invalid("Cannot create thumbnail color space"))?;
    let context = unsafe {
        CGBitmapContextCreate(
            std::ptr::null_mut(),
            width,
            height,
            8,
            width * 4,
            Some(&colors),
            1,
        )
    }
    .ok_or_else(|| limit("Cannot allocate bounded thumbnail bitmap"))?;
    CGContext::draw_image(
        Some(&context),
        NSRect::new(
            NSPoint::new(0., 0.),
            NSSize::new(width as f64, height as f64),
        ),
        Some(image),
    );
    let scaled = CGBitmapContextCreateImage(Some(&context))
        .ok_or_else(|| invalid("Cannot create thumbnail image"))?;
    let data = NSMutableData::new();
    let png_type = NSString::from_str("public.png");
    let destination = unsafe {
        CGImageDestinationCreateWithData(
            (&*data as *const NSMutableData).cast(),
            &*png_type,
            1,
            std::ptr::null(),
        )
    };
    if destination.is_null() {
        return Err(invalid("Cannot create PNG encoder"));
    }
    unsafe {
        CGImageDestinationAddImage(destination, &*scaled, std::ptr::null());
    }
    let done = unsafe { CGImageDestinationFinalize(destination) };
    unsafe {
        CFRelease(destination);
    }
    if !done {
        return Err(invalid("Native PNG encoder failed"));
    }
    Ok((data.to_vec(), width as u32, height as u32))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unsupported_media_keeps_its_icon_kind_after_cache_reload() {
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("unreadable.mov");
        fs::write(&source, b"not a movie").unwrap();
        let service = ThumbnailService::new(dir.path().join("cache")).unwrap();
        let generated = service.thumbnail(&source, 64).unwrap();
        assert_eq!(generated.kind, ThumbnailKind::Icon);
        let reloaded = service.thumbnail(&source, 64).unwrap();
        assert_eq!(
            reloaded.kind, generated.kind,
            "cached icons must not become real previews"
        );
        assert_eq!(reloaded.path, generated.path);
    }

    #[test]
    fn cache_identity_changes_for_replacement_size_and_blur() {
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("image.png");
        fs::write(&source, b"one").unwrap();
        let first = identity_key(&source, 64, 0).unwrap();
        assert_ne!(first, identity_key(&source, 128, 0).unwrap());
        assert_ne!(first, identity_key(&source, 64, 5).unwrap());
        fs::write(&source, b"changed contents").unwrap();
        assert_ne!(first, identity_key(&source, 64, 0).unwrap());
    }
    #[test]
    fn wallpaper_file_url_keeps_original_path_bytes_through_cache() {
        use std::os::unix::ffi::OsStrExt;
        let dir = tempfile::tempdir().unwrap();
        let path = dir
            .path()
            .join(std::ffi::OsStr::from_bytes(b"wall-\xff.png"));
        let source = url::Url::from_file_path(&path).unwrap();
        assert_eq!(source.to_file_path().unwrap(), path);
        let mut bytes = std::io::Cursor::new(Vec::new());
        image::RgbaImage::from_pixel(24, 16, image::Rgba([42, 70, 125, 255]))
            .write_to(&mut bytes, image::ImageFormat::Png)
            .unwrap();
        let (path, source) = match fs::write(&path, bytes.get_ref()) {
            Ok(()) => (path, source),
            Err(e) if matches!(e.raw_os_error(), Some(libc::EILSEQ | libc::EINVAL)) => {
                // 部分卷拒绝非 UTF-8 文件名。仍验证带保留字符的真实文件，明确记录限制。
                eprintln!(
                    "Volume rejected non-UTF-8 filename ({e}); testing an escaped Unicode filename instead"
                );
                let path = dir.path().join("壁纸 #100%.png");
                fs::write(&path, bytes.get_ref()).unwrap();
                let source = url::Url::from_file_path(&path).unwrap();
                (path, source)
            }
            Err(e) => panic!("Cannot create wallpaper fixture: {e}"),
        };
        let service = ThumbnailService::new(dir.path().join("cache")).unwrap();
        let image = service.wallpaper(source.as_str(), 0).unwrap();
        assert_eq!(image.kind, ThumbnailKind::Wallpaper);
        assert_eq!(
            service.wallpaper(source.as_str(), 0).unwrap().path,
            image.path
        );
        assert_eq!(fs::read(&path).unwrap(), *bytes.get_ref());
        assert!(image::open(&image.path).unwrap().width() > 0);
    }

    #[test]
    fn direct_wallpaper_decoder_accepts_png_when_quick_look_does_not() {
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("wallpaper.png");
        image::RgbaImage::from_fn(600, 400, |x, y| {
            image::Rgba([(x % 256) as u8, (y % 256) as u8, 90, 255])
        })
        .save(&source)
        .unwrap();
        let (bytes, width, height, kind) = direct_wallpaper(&source, 128).unwrap();
        assert_eq!(kind, ThumbnailKind::Wallpaper);
        let decoded = image::load_from_memory_with_format(&bytes, image::ImageFormat::Png).unwrap();
        assert_eq!((width, height), (128, 85));
        assert_eq!((decoded.width(), decoded.height()), (width, height));
    }
    #[test]
    fn concurrent_jobs_are_bounded_and_permits_recover() {
        let dir = tempfile::tempdir().unwrap();
        let service = ThumbnailService::new(dir.path().to_owned()).unwrap();
        let held: Vec<_> = (0..4).map(|_| service.permit().unwrap()).collect();
        assert!(matches!(
            service.permit(),
            Err(AppError {
                kind: AppErrorKind::Busy,
                ..
            })
        ));
        drop(held);
        assert!(service.permit().is_ok());
        assert!(service.thumbnail(Path::new("relative"), 8192).is_err());
        assert!(service.wallpaper("file:///tmp/x", 101).is_err());
    }
    #[test]
    fn clearing_cache_only_removes_service_completed_images() {
        let dir = tempfile::tempdir().unwrap();
        let service = ThumbnailService::new(dir.path().to_owned()).unwrap();
        for name in [
            "thumb-1.png",
            "wall-2.png",
            "wallpaper-inflight.jpg",
            "unrelated.png",
        ] {
            fs::write(dir.path().join(name), b"fixture").unwrap();
        }
        assert_eq!(service.clear_cache().unwrap(), 2);
        assert!(dir.path().join("wallpaper-inflight.jpg").exists());
        assert!(dir.path().join("unrelated.png").exists());
    }
}
