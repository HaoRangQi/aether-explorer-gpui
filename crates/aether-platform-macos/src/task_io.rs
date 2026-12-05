//! macOS 文件任务使用检查点取消；阻塞设备通过卷恢复入口处理。
pub const RETRY_INTERVAL: Option<std::time::Duration> = None;
pub fn cancel<T>(_: &std::thread::JoinHandle<T>) -> aether_core::Result<bool> {
    Ok(false)
}
