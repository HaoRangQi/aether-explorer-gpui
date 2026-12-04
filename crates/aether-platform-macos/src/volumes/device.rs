//! 查询挂载卷的设备协议，区分物理外置设备与磁盘映像。
use objc2::{rc::Retained, runtime::AnyObject};
use objc2_foundation::{NSDictionary, NSString, NSURL};
use std::{ffi::c_void, path::Path, ptr};

#[link(name = "DiskArbitration", kind = "framework")]
unsafe extern "C" {
    static kDADiskDescriptionDeviceProtocolKey: *const NSString;
    fn DASessionCreate(allocator: *const c_void) -> *const c_void;
    fn DADiskCreateFromVolumePath(
        allocator: *const c_void,
        session: *const c_void,
        path: *const c_void,
    ) -> *const c_void;
    fn DADiskCopyDescription(disk: *const c_void) -> *mut NSDictionary<NSString, AnyObject>;
}

#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    fn CFRelease(value: *const c_void);
}

pub(super) fn protocol(path: &Path) -> Option<String> {
    let url = crate::workspace::file_url_with_directory(path, true).ok()?;
    // Create/Copy 返回的对象各释放一次；CFURL/NSDictionary 与 Foundation 可桥接。
    unsafe {
        let session = DASessionCreate(ptr::null());
        if session.is_null() {
            return None;
        }
        let disk = DADiskCreateFromVolumePath(ptr::null(), session, (&*url as *const NSURL).cast());
        CFRelease(session);
        if disk.is_null() {
            return None;
        }
        let description = DADiskCopyDescription(disk);
        CFRelease(disk);
        let description = Retained::from_raw(description)?;
        let key = kDADiskDescriptionDeviceProtocolKey.as_ref()?;
        description
            .objectForKey(key)?
            .downcast_ref::<NSString>()
            .map(ToString::to_string)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn root_device_protocol_can_be_read_without_mounting_or_ejecting() {
        assert!(protocol(Path::new("/")).is_some_and(|value| !value.is_empty()));
        assert!(protocol(Path::new("/aether-volume-that-does-not-exist")).is_none());
    }
}
