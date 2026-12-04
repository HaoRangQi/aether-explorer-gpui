//! 每次后台 Shell 作业使用独立 STA；原生模态对话框自带消息循环。
use aether_core::{AppError, Result};
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoUninitialize};
pub fn sta<T>(job: impl FnOnce() -> Result<T>) -> Result<T> {
    unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }
        .ok()
        .map_err(crate::native_error)?;
    struct Guard;
    impl Drop for Guard {
        fn drop(&mut self) {
            unsafe { CoUninitialize() }
        }
    }
    let _guard = Guard;
    job()
}
pub fn background<T: Send + 'static, F: FnOnce() -> Result<T> + Send + 'static>(
    job: F,
) -> impl std::future::Future<Output = Result<T>> + use<T, F> {
    let (tx, rx) = tokio::sync::oneshot::channel();
    let started = std::thread::Builder::new()
        .name("aether-windows-shell".into())
        .spawn(move || {
            let _ = tx.send(sta(job));
        });
    async move {
        started
            .map_err(|e| AppError::internal(format!("Cannot start Windows Shell worker: {e}")))?;
        rx.await
            .map_err(|_| AppError::internal("Windows Shell worker stopped"))?
    }
}
