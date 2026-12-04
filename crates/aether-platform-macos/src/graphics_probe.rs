//! visual-test 专用的 Metal 与进程驻留取样；不向 UI 层交付原生对象。
use anyhow::{Context as _, Result, ensure};
use objc2::{msg_send, rc::Retained, runtime::AnyObject};
use std::mem::{MaybeUninit, size_of};

#[link(name = "Metal", kind = "framework")]
unsafe extern "C" {
    fn MTLCreateSystemDefaultDevice() -> *mut AnyObject;
}

#[derive(Clone, Copy, Debug)]
pub struct GraphicsResidency {
    pub device_registry_id: u64,
    pub metal_allocated_bytes: usize,
    pub rss_bytes: u64,
}

pub fn graphics_residency() -> Result<GraphicsResidency> {
    // Create 返回 +1 对象，由 Retained 在本函数末尾释放。
    let device = unsafe { Retained::from_raw(MTLCreateSystemDefaultDevice()) }
        .context("Metal default device is unavailable")?;
    let device_registry_id = unsafe { msg_send![&*device, registryID] };
    let metal_allocated_bytes = unsafe { msg_send![&*device, currentAllocatedSize] };
    let mut info = MaybeUninit::<libc::proc_taskinfo>::uninit();
    let length = size_of::<libc::proc_taskinfo>();
    // 内核只写入给定的定长 struct；检查完整返回长度后才读取。
    let copied = unsafe {
        libc::proc_pidinfo(
            libc::getpid(),
            libc::PROC_PIDTASKINFO,
            0,
            info.as_mut_ptr().cast(),
            length as i32,
        )
    };
    ensure!(
        copied == length as i32,
        "process residency sample failed: {}",
        std::io::Error::last_os_error()
    );
    let rss_bytes = unsafe { info.assume_init() }.pti_resident_size;
    Ok(GraphicsResidency {
        device_registry_id,
        metal_allocated_bytes,
        rss_bytes,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn graphics_residency_reports_the_actual_metal_device_and_current_process_rss() {
        let sample = graphics_residency().expect("native residency sample");
        assert!(sample.device_registry_id > 0);
        assert!(sample.rss_bytes > 0);
    }
}
