//! Shell 在工作线程生成缩略图；GPUI 只接收有界 PNG 和缓存路径。
use aether_core::{AppError, AppErrorKind, ObjectIdentity, Result};
use image::{DynamicImage, ImageFormat};
use std::{
    collections::hash_map::DefaultHasher,
    fs,
    hash::{Hash, Hasher},
    io::{Cursor, Read},
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};
use windows::{
    Win32::{
        Foundation::SIZE,
        UI::Shell::{IShellItemImageFactory, SHCreateItemFromParsingName, SIIGBF_RESIZETOFIT},
    },
    core::PCWSTR,
};
use windows_sys::Win32::Graphics::Gdi::*;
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
    writes: Mutex<()>,
}
fn invalid(message: &str) -> AppError {
    AppError::new(AppErrorKind::InvalidPath, message)
}
impl ThumbnailService {
    pub fn new(cache: PathBuf) -> Result<Self> {
        if !cache.is_absolute() {
            return Err(invalid("Thumbnail cache requires an absolute directory"));
        }
        fs::create_dir_all(&cache).map_err(|e| crate::io_error(e, &cache))?;
        Ok(Self(Arc::new(Service {
            cache,
            writes: Mutex::new(()),
        })))
    }
    pub fn clear_cache(&self) -> Result<usize> {
        let _lock = self
            .0
            .writes
            .lock()
            .map_err(|_| AppError::internal("Thumbnail cache lock failed"))?;
        let mut count = 0;
        for entry in fs::read_dir(&self.0.cache).map_err(|e| crate::io_error(e, &self.0.cache))? {
            let entry = entry.map_err(|e| crate::io_error(e, &self.0.cache))?;
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if (name.starts_with("thumb-") || name.starts_with("wall-"))
                && name.ends_with(".png")
                && entry
                    .file_type()
                    .map_err(|e| crate::io_error(e, &entry.path()))?
                    .is_file()
            {
                fs::remove_file(entry.path()).map_err(|e| crate::io_error(e, &entry.path()))?;
                count += 1;
            }
        }
        Ok(count)
    }
    pub fn thumbnail(&self, path: &Path, pixel_size: u32) -> Result<Thumbnail> {
        if !(32..=512).contains(&pixel_size) {
            return Err(invalid("Thumbnail size must be 32–512 pixels"));
        }
        let before = ObjectIdentity::read(path)?;
        let mut hash = DefaultHasher::new();
        path.hash(&mut hash);
        format!("{before:?}").hash(&mut hash);
        pixel_size.hash(&mut hash);
        let output = self
            .0
            .cache
            .join(format!("thumb-{:016x}.png", hash.finish()));
        let kind = if path.is_dir() {
            ThumbnailKind::Icon
        } else {
            ThumbnailKind::Preview
        };
        if output.is_file()
            && let Ok((width, height)) = image::image_dimensions(&output)
        {
            return Ok(Thumbnail {
                path: output,
                width,
                height,
                kind,
            });
        }
        let (bytes, width, height) = shell_png(path, pixel_size)?;
        if ObjectIdentity::read(path)? != before {
            return Err(AppError::new(
                AppErrorKind::SourceChanged,
                "File changed while generating thumbnail",
            ));
        }
        self.persist(&output, &bytes)?;
        Ok(Thumbnail {
            path: output,
            width,
            height,
            kind,
        })
    }
    pub fn wallpaper(&self, source: &str, blur: u32) -> Result<Thumbnail> {
        if blur > 100 {
            return Err(invalid("Wallpaper blur must be 0–100"));
        }
        let bytes = match url::Url::parse(source).ok() {
            Some(url) if matches!(url.scheme(), "https" | "http") => {
                if !url.username().is_empty() || url.password().is_some() {
                    return Err(invalid("Wallpaper URLs cannot contain credentials"));
                }
                let response = reqwest::blocking::Client::builder()
                    .timeout(std::time::Duration::from_secs(20))
                    .redirect(reqwest::redirect::Policy::limited(3))
                    .build()
                    .and_then(|client| client.get(url).send())
                    .and_then(reqwest::blocking::Response::error_for_status)
                    .map_err(|_| {
                        AppError::new(AppErrorKind::Network, "Wallpaper download failed")
                    })?;
                let mut bytes = Vec::new();
                response
                    .take(20 * 1024 * 1024 + 1)
                    .read_to_end(&mut bytes)
                    .map_err(|e| crate::io_error(e, &self.0.cache))?;
                bytes
            }
            parsed => {
                let path = match parsed {
                    Some(url) if url.scheme() == "file" => url
                        .to_file_path()
                        .map_err(|_| invalid("Invalid wallpaper file URL"))?,
                    _ => PathBuf::from(source),
                };
                let file = fs::File::open(&path).map_err(|e| crate::io_error(e, &path))?;
                let mut bytes = Vec::new();
                file.take(20 * 1024 * 1024 + 1)
                    .read_to_end(&mut bytes)
                    .map_err(|e| crate::io_error(e, &path))?;
                bytes
            }
        };
        if bytes.len() > 20 * 1024 * 1024 {
            return Err(invalid("Wallpaper exceeds 20 MiB"));
        }
        let mut hash = DefaultHasher::new();
        bytes.hash(&mut hash);
        blur.hash(&mut hash);
        let output = self
            .0
            .cache
            .join(format!("wall-{:016x}.png", hash.finish()));
        let mut reader = image::ImageReader::new(Cursor::new(bytes))
            .with_guessed_format()
            .map_err(|_| invalid("Unknown wallpaper format"))?;
        // Strict dimensions cap decoded RGBA pixels at 64 MiB; max_alloc is an
        // additional best-effort guard for decoder-specific intermediate buffers.
        let mut limits = image::Limits::default();
        limits.max_image_width = Some(4096);
        limits.max_image_height = Some(4096);
        limits.max_alloc = Some(64 * 1024 * 1024);
        reader.limits(limits);
        let image = reader
            .decode()
            .map_err(|_| invalid("Cannot decode wallpaper"))?
            .thumbnail(2048, 2048);
        let image = if blur == 0 {
            image
        } else {
            image.blur(blur as f32)
        };
        let (width, height) = (image.width(), image.height());
        let mut png = Cursor::new(Vec::new());
        image
            .write_to(&mut png, ImageFormat::Png)
            .map_err(|_| invalid("Cannot encode wallpaper"))?;
        self.persist(&output, &png.into_inner())?;
        Ok(Thumbnail {
            path: output,
            width,
            height,
            kind: ThumbnailKind::Wallpaper,
        })
    }
    fn persist(&self, output: &Path, bytes: &[u8]) -> Result<()> {
        let _lock = self
            .0
            .writes
            .lock()
            .map_err(|_| AppError::internal("Thumbnail cache lock failed"))?;
        if output.exists() {
            return Ok(());
        }
        let temp = self.0.cache.join(format!(".{}.tmp", uuid::Uuid::new_v4()));
        let result = (|| {
            fs::write(&temp, bytes)?;
            let source = crate::wide::wide(&temp);
            let destination = crate::wide::wide(output);
            let replaced = unsafe {
                windows_sys::Win32::Storage::FileSystem::MoveFileExW(
                    source.as_ptr(),
                    destination.as_ptr(),
                    windows_sys::Win32::Storage::FileSystem::MOVEFILE_REPLACE_EXISTING
                        | windows_sys::Win32::Storage::FileSystem::MOVEFILE_WRITE_THROUGH,
                )
            };
            if replaced == 0 {
                Err(std::io::Error::last_os_error())
            } else {
                Ok(())
            }
        })();
        let _ = fs::remove_file(&temp);
        result.map_err(|e| crate::io_error(e, output))?;
        // 缓存有界，清理最老的完成项，不触碰其他服务的文件。
        let mut entries = Vec::new();
        for item in fs::read_dir(&self.0.cache).map_err(|e| crate::io_error(e, &self.0.cache))? {
            let entry = item.map_err(|e| crate::io_error(e, &self.0.cache))?;
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if !(name.starts_with("thumb-") || name.starts_with("wall-")) || !name.ends_with(".png")
            {
                continue;
            }
            let file_type = entry
                .file_type()
                .map_err(|e| crate::io_error(e, &entry.path()))?;
            if !file_type.is_file() {
                continue;
            }
            let metadata = entry
                .metadata()
                .map_err(|e| crate::io_error(e, &entry.path()))?;
            let modified = metadata
                .modified()
                .map_err(|e| crate::io_error(e, &entry.path()))?;
            entries.push((modified, metadata.len(), entry.path()));
        }
        entries.sort_by_key(|entry| entry.0);
        let mut total: u64 = entries.iter().map(|entry| entry.1).sum();
        let mut count = entries.len();
        for (_, size, path) in entries {
            if count <= 512 && total <= 128 * 1024 * 1024 {
                break;
            }
            if path != output {
                fs::remove_file(&path).map_err(|e| crate::io_error(e, &path))?;
                total -= size;
                count -= 1;
            }
        }
        Ok(())
    }
}
pub(crate) fn shell_png(path: &Path, size: u32) -> Result<(Vec<u8>, u32, u32)> {
    super::shell::sta(|| {
        let factory: IShellItemImageFactory =
            unsafe { SHCreateItemFromParsingName(PCWSTR(crate::wide::wide(path).as_ptr()), None) }
                .map_err(crate::native_error)?;
        let bitmap = unsafe {
            factory.GetImage(
                SIZE {
                    cx: size as i32,
                    cy: size as i32,
                },
                SIIGBF_RESIZETOFIT,
            )
        }
        .map_err(crate::native_error)?;
        struct Bitmap(HBITMAP);
        impl Drop for Bitmap {
            fn drop(&mut self) {
                unsafe {
                    DeleteObject(self.0);
                }
            }
        }
        let bitmap = Bitmap(bitmap.0);
        let mut object = BITMAP::default();
        if unsafe {
            GetObjectW(
                bitmap.0,
                std::mem::size_of::<BITMAP>() as i32,
                (&mut object as *mut BITMAP).cast(),
            )
        } == 0
        {
            return Err(crate::last_error());
        }
        let (width, height) = (
            object.bmWidth.unsigned_abs(),
            object.bmHeight.unsigned_abs(),
        );
        if width == 0 || height == 0 || width > 2048 || height > 2048 {
            return Err(invalid("Invalid Shell bitmap size"));
        }
        let mut info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: width as i32,
                biHeight: -(height as i32),
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut pixels = vec![0u8; width as usize * height as usize * 4];
        let dc = unsafe { GetDC(std::ptr::null_mut()) };
        if dc.is_null() {
            return Err(crate::last_error());
        }
        let copied = unsafe {
            GetDIBits(
                dc,
                bitmap.0,
                0,
                height,
                pixels.as_mut_ptr().cast(),
                &mut info,
                DIB_RGB_COLORS,
            )
        };
        unsafe {
            ReleaseDC(std::ptr::null_mut(), dc);
        }
        if copied != height as i32 {
            return Err(crate::last_error());
        }
        let opaque = pixels.as_chunks::<4>().0.iter().all(|pixel| pixel[3] == 0);
        for pixel in pixels.as_chunks_mut::<4>().0 {
            pixel.swap(0, 2);
            if opaque {
                pixel[3] = 255;
            } else if pixel[3] > 0 {
                let alpha = pixel[3] as u32;
                for channel in &mut pixel[..3] {
                    *channel = ((*channel as u32 * 255) / alpha).min(255) as u8;
                }
            }
        }
        let image = image::RgbaImage::from_raw(width, height, pixels)
            .ok_or_else(|| invalid("Invalid Shell bitmap"))?;
        let mut output = Cursor::new(Vec::new());
        DynamicImage::ImageRgba8(image)
            .write_to(&mut output, ImageFormat::Png)
            .map_err(|_| invalid("Cannot encode thumbnail"))?;
        Ok((output.into_inner(), width, height))
    })
}
