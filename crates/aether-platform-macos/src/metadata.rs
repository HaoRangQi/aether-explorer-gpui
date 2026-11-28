//! Bounded native metadata lookup for local image, audio, and video previews.
use aether_core::{AppError, AppErrorKind, Result};
use block2::RcBlock;
use objc2::{
    encode::{Encode, Encoding},
    msg_send,
    rc::{Allocated, Retained, autoreleasepool},
    runtime::{AnyClass, AnyObject},
};
use objc2_foundation::{NSArray, NSDictionary, NSNumber, NSSize, NSString, NSURL};
use std::{ffi::c_void, path::Path, ptr, sync::mpsc, time::Duration};

#[link(name = "ImageIO", kind = "framework")]
unsafe extern "C" {
    fn CGImageSourceCreateWithURL(url: *const NSURL, options: *const c_void) -> *const c_void;
    fn CGImageSourceGetType(source: *const c_void) -> *const c_void;
    fn CGImageSourceCopyPropertiesAtIndex(
        source: *const c_void,
        index: usize,
        options: *const c_void,
    ) -> *const c_void;
    static kCGImageSourceShouldCache: *const NSString;
    static kCGImagePropertyPixelWidth: *const c_void;
    static kCGImagePropertyPixelHeight: *const c_void;
}

#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    fn CFRelease(value: *const c_void);
    fn CFDictionaryGetValue(dictionary: *const c_void, key: *const c_void) -> *const c_void;
    fn CFGetTypeID(value: *const c_void) -> usize;
    fn CFNumberGetTypeID() -> usize;
    fn CFNumberGetValue(number: *const c_void, kind: isize, value: *mut i64) -> bool;
}

#[link(name = "AVFoundation", kind = "framework")]
unsafe extern "C" {
    static AVMediaTypeVideo: *const NSString;
    static AVURLAssetReferenceRestrictionsKey: *const NSString;
}

struct CfOwned(*const c_void);
impl Drop for CfOwned {
    fn drop(&mut self) {
        unsafe { CFRelease(self.0) };
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
struct CMTime {
    value: i64,
    timescale: i32,
    flags: u32,
    epoch: i64,
}

// CMTime is an anonymous C struct in CoreMedia/CMTime.h.
unsafe impl Encode for CMTime {
    const ENCODING: Encoding = Encoding::Struct(
        "?",
        &[i64::ENCODING, i32::ENCODING, u32::ENCODING, i64::ENCODING],
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
struct CGAffineTransform {
    a: f64,
    b: f64,
    c: f64,
    d: f64,
    tx: f64,
    ty: f64,
}

// The installed CoreGraphics crate exposes transform functions, but not this type.
unsafe impl Encode for CGAffineTransform {
    const ENCODING: Encoding = Encoding::Struct("CGAffineTransform", &[f64::ENCODING; 6]);
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MediaMetadata {
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub duration_seconds: Option<f64>,
}

/// Blocking worker API; native objects never cross into the UI thread.
pub fn media_metadata(path: &Path) -> Result<MediaMetadata> {
    autoreleasepool(|_| {
        if !path.is_absolute() {
            return Err(AppError::new(
                AppErrorKind::InvalidPath,
                "An absolute local path is required",
            ));
        }
        let metadata = std::fs::metadata(path).map_err(|error| super::io_error(error, path))?;
        if !metadata.is_file() {
            return Err(AppError::new(
                AppErrorKind::InvalidPath,
                "Media must be a local regular file",
            ));
        }
        let url = super::workspace::file_url(path)?;
        if let Some(image) = image_metadata(&url)? {
            return Ok(image);
        }
        asset_metadata(&url)
    })
}

fn image_metadata(url: &NSURL) -> Result<Option<MediaMetadata>> {
    let cache = NSNumber::new_bool(false);
    let options = NSDictionary::from_slices(&[unsafe { &*kCGImageSourceShouldCache }], &[&*cache]);
    let options = (&*options as *const NSDictionary<NSString, NSNumber>).cast();
    let source = unsafe { CGImageSourceCreateWithURL(url, options) };
    if source.is_null() {
        return Ok(None);
    }
    let source = CfOwned(source);
    if unsafe { CGImageSourceGetType(source.0) }.is_null() {
        return Ok(None);
    }
    // Only property dictionaries are read; no image or thumbnail is decoded.
    let properties = unsafe { CGImageSourceCopyPropertiesAtIndex(source.0, 0, options) };
    if properties.is_null() {
        return Err(unsupported("Image metadata could not be read"));
    }
    let properties = CfOwned(properties);
    Ok(Some(MediaMetadata {
        width: unsafe { image_dimension(properties.0, kCGImagePropertyPixelWidth) },
        height: unsafe { image_dimension(properties.0, kCGImagePropertyPixelHeight) },
        duration_seconds: None,
    }))
}

unsafe fn image_dimension(properties: *const c_void, key: *const c_void) -> Option<u32> {
    let number = unsafe { CFDictionaryGetValue(properties, key) };
    if number.is_null() || unsafe { CFGetTypeID(number) != CFNumberGetTypeID() } {
        return None;
    }
    let mut value = 0i64;
    // kCFNumberSInt64Type = 4.
    if !unsafe { CFNumberGetValue(number, 4, &mut value) } || value <= 0 {
        return None;
    }
    u32::try_from(value).ok()
}

fn asset_metadata(url: &NSURL) -> Result<MediaMetadata> {
    let class = AnyClass::get(c"AVURLAsset")
        .ok_or_else(|| unsupported("AVFoundation metadata is unavailable"))?;
    // A local preview must not follow a movie's external file or network references.
    let restrictions = NSNumber::new_u64(0xffff);
    let options = NSDictionary::from_slices(
        &[unsafe { &*AVURLAssetReferenceRestrictionsKey }],
        &[&*restrictions],
    );
    let allocated: Allocated<AnyObject> = unsafe { msg_send![class, alloc] };
    let asset: Retained<AnyObject> =
        unsafe { msg_send![allocated, initWithURL:url, options:&*options] };
    load_properties(&asset, &asset, &["duration", "tracks"])?;
    let duration: CMTime = unsafe { msg_send![&*asset, duration] };
    let duration_seconds =
        (duration.flags & 0x1d == 1 && duration.timescale > 0 && duration.value >= 0)
            .then(|| duration.value as f64 / duration.timescale as f64);
    let tracks: Retained<NSArray<AnyObject>> =
        unsafe { msg_send![&*asset, tracksWithMediaType:&*AVMediaTypeVideo] };
    let mut result = MediaMetadata {
        duration_seconds,
        ..MediaMetadata::default()
    };
    if let Some(track) = tracks.firstObject() {
        load_properties(&track, &asset, &["naturalSize", "preferredTransform"])?;
        let size: NSSize = unsafe { msg_send![&*track, naturalSize] };
        let transform: CGAffineTransform = unsafe { msg_send![&*track, preferredTransform] };
        // Bounding dimensions preserve quarter-turn rotation and mirrored tracks.
        result.width = dimension(size.width * transform.a.abs() + size.height * transform.c.abs());
        result.height = dimension(size.width * transform.b.abs() + size.height * transform.d.abs());
    }
    Ok(result)
}

fn dimension(value: f64) -> Option<u32> {
    (value.is_finite() && value >= 1.0 && value <= u32::MAX as f64).then(|| value.round() as u32)
}

fn load_properties(object: &AnyObject, asset: &AnyObject, names: &[&str]) -> Result<()> {
    let strings: Vec<_> = names.iter().map(|name| NSString::from_str(name)).collect();
    let keys = NSArray::from_retained_slice(&strings);
    let (sender, receiver) = mpsc::sync_channel(1);
    let completion = RcBlock::new(move || {
        let _ = sender.send(());
    });
    unsafe {
        let _: () = msg_send![object, loadValuesAsynchronouslyForKeys:&*keys, completionHandler:&*completion];
    }
    if receiver.recv_timeout(Duration::from_secs(5)).is_err() {
        unsafe {
            let _: () = msg_send![asset, cancelLoading];
        }
        return Err(AppError::new(
            AppErrorKind::Busy,
            "Media metadata loading timed out",
        ));
    }
    for key in strings {
        let status: isize = unsafe {
            msg_send![object, statusOfValueForKey:&*key, error:ptr::null_mut::<*mut AnyObject>()]
        };
        if status != 2 {
            // AVKeyValueStatusLoaded
            return Err(unsupported("Media metadata could not be loaded"));
        }
    }
    Ok(())
}

fn unsupported(detail: &str) -> AppError {
    AppError::new(AppErrorKind::Unsupported, detail)
}
