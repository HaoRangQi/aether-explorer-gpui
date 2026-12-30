//! 查询挂载卷的设备协议，区分物理外置设备与磁盘映像。
use objc2::{rc::Retained, runtime::AnyObject};
use objc2_foundation::{NSDictionary, NSNumber, NSString, NSURL};
use std::{ffi::c_void, path::Path, ptr};

#[link(name = "DiskArbitration", kind = "framework")]
unsafe extern "C" {
    static kDADiskDescriptionDeviceProtocolKey: *const NSString;
    static kDADiskDescriptionDeviceModelKey: *const NSString;
    static kDADiskDescriptionMediaEjectableKey: *const NSString;
    static kDADiskDescriptionVolumeUUIDKey: *const NSString;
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
    fn CFUUIDCreateString(allocator: *const c_void, uuid: *const c_void) -> *mut NSString;
}

#[derive(Default)]
pub(super) struct Device {
    pub protocol: Option<String>,
    pub uuid: Option<String>,
    pub ejectable_image: bool,
}

/// 同一次系统快照提供协议、设备类型和卷标识，不为每个映像启动子进程。
pub(super) fn describe(path: &Path) -> Option<Device> {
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
        let string = |key: *const NSString| {
            description
                .objectForKey(key.as_ref()?)?
                .downcast_ref::<NSString>()
                .map(ToString::to_string)
        };
        let protocol = string(kDADiskDescriptionDeviceProtocolKey);
        let ejectable_image = matches!(
            protocol.as_deref(),
            Some("Virtual Interface" | "Disk Image")
        ) && string(kDADiskDescriptionDeviceModelKey).as_deref()
            == Some("Disk Image")
            && description
                .objectForKey(kDADiskDescriptionMediaEjectableKey.as_ref()?)
                .is_some_and(|value| {
                    value
                        .downcast_ref::<NSNumber>()
                        .is_some_and(NSNumber::boolValue)
                });
        let uuid = description
            .objectForKey(kDADiskDescriptionVolumeUUIDKey.as_ref()?)
            .and_then(|uuid| {
                let text = CFUUIDCreateString(ptr::null(), (&*uuid as *const AnyObject).cast());
                Retained::from_raw(text).map(|text| text.to_string())
            });
        Some(Device {
            protocol,
            uuid,
            ejectable_image,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "requires a host exposing the root volume's device protocol"]
    fn root_device_protocol_can_be_read_without_mounting_or_ejecting() {
        // 虚拟化主机可能不提供设备协议；有真实元数据的主机显式运行此探针。
        assert!(
            describe(Path::new("/"))
                .and_then(|d| d.protocol)
                .is_some_and(|value| !value.is_empty())
        );
    }

    #[test]
    fn missing_volume_has_no_device_protocol() {
        let root = tempfile::tempdir().unwrap();
        assert!(describe(&root.path().join("missing-volume")).is_none());
    }
}
