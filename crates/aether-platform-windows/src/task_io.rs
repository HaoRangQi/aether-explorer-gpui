//! 请求取消指定任务线程的同步 I/O，实际完成仍由工作线程确认。
use std::os::windows::io::AsRawHandle;
use windows_sys::Win32::{Foundation::ERROR_NOT_FOUND, System::IO::CancelSynchronousIo};

// 覆盖 token 检查与进入系统调用之间的竞争窗口。
pub const RETRY_INTERVAL: Option<std::time::Duration> = Some(std::time::Duration::from_millis(250));

pub fn cancel<T>(worker: &std::thread::JoinHandle<T>) -> aether_core::Result<bool> {
    if unsafe { CancelSynchronousIo(worker.as_raw_handle()) } != 0 {
        return Ok(true);
    }
    let error = std::io::Error::last_os_error();
    if error.raw_os_error() == Some(ERROR_NOT_FOUND as i32) {
        return Ok(false);
    }
    Err(aether_core::AppError::internal(format!(
        "Could not request I/O cancellation: {error}"
    )))
}
