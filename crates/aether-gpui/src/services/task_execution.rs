use super::AppServices;
use aether_core::{
    AppError, AppErrorKind, CancelToken, OperationContext, OperationResult, TaskState,
};
use std::{path::PathBuf, sync::Arc};

impl AppServices {
    /// A single queue and cancellation registry owns every file-changing UI path.
    pub fn submit_task(
        self: &Arc<Self>,
        id: String,
        title: impl Into<String>,
        work: impl FnOnce(&OperationContext) -> aether_core::Result<OperationResult> + Send + 'static,
    ) -> aether_core::Result<bool> {
        self.submit_task_with_paths(id, title, Vec::new(), work)
    }

    pub fn submit_task_with_paths(
        self: &Arc<Self>,
        id: String,
        title: impl Into<String>,
        paths: Vec<PathBuf>,
        work: impl FnOnce(&OperationContext) -> aether_core::Result<OperationResult> + Send + 'static,
    ) -> aether_core::Result<bool> {
        if aether_platform::updater::installation_pending() {
            return Err(aether_core::AppError::new(
                aether_core::AppErrorKind::Busy,
                "An update is about to install. Please wait.",
            ));
        }
        let cancel = CancelToken::new();
        if !self
            .tasks
            .register_with_paths(&id, title, paths, cancel.clone())
        {
            return Ok(false);
        }
        let services = self.clone();
        self.runtime.spawn(async move {
            let outcome = execute_queued(
                services.tasks.clone(),
                services.operation_slots.clone(),
                services.task_events.clone(),
                id.clone(),
                cancel,
                work,
            )
            .await;
            let result = outcome.unwrap_or_else(|error| OperationResult {
                operation_id: id.clone(),
                state: if error.kind == AppErrorKind::Cancelled {
                    TaskState::Cancelled
                } else {
                    TaskState::Failed
                },
                effects: Vec::new(),
                warnings: vec![error],
            });
            services.tasks.finish(&id, result);
            let _ = services.task_events.send(());
        });
        let _ = self.task_events.send(());
        Ok(true)
    }

    pub fn cancel_task(&self, id: &str) -> aether_core::Result<TaskState> {
        let state = self.tasks.cancel(id)?;
        let _ = self.task_events.send(());
        Ok(state)
    }
}

async fn execute_queued(
    tasks: Arc<aether_core::transfer::TransferManager>,
    slots: Arc<tokio::sync::Semaphore>,
    events: tokio::sync::broadcast::Sender<()>,
    id: String,
    cancel: CancelToken,
    work: impl FnOnce(&OperationContext) -> aether_core::Result<OperationResult> + Send + 'static,
) -> aether_core::Result<OperationResult> {
    let _permit = tokio::select! {
        biased;
        _ = cancel.cancelled() => { cancel.check()?; unreachable!() },
        permit = slots.acquire_owned() => permit.map_err(|error| AppError::internal(error.to_string()))?,
    };
    tasks.start(&id)?;
    let _ = events.send(());
    let context = OperationContext {
        cancel: cancel.clone(),
        progress: Some(Arc::new(move |progress| {
            tasks.report(&id, progress);
            let _ = events.send(());
        })),
    };
    let (send, receive) = tokio::sync::oneshot::channel();
    // 专属线程不会被运行时复用；系统 I/O 取消只能指向这一项任务。
    let worker = std::thread::Builder::new()
        .name("aether-file-task".into())
        .spawn(move || {
            let result = context.cancel.check().and_then(|_| work(&context));
            let _ = send.send(result);
        })
        .map_err(|error| AppError::internal(error.to_string()))?;
    wait_for_worker(
        receive,
        cancel,
        aether_platform::task_io::RETRY_INTERVAL,
        || aether_platform::task_io::cancel(&worker),
    )
    .await
}

async fn wait_for_worker(
    mut receive: tokio::sync::oneshot::Receiver<aether_core::Result<OperationResult>>,
    cancel: CancelToken,
    retry_interval: Option<std::time::Duration>,
    mut interrupt: impl FnMut() -> aether_core::Result<bool>,
) -> aether_core::Result<OperationResult> {
    let mut interruption = tokio::select! {
        biased;
        result = &mut receive => return result.map_err(|_| AppError::internal("File task worker exited unexpectedly"))?,
        _ = cancel.cancelled() => interrupt(),
    };
    // 不能 abort 后宣称停止：保留槽位，直到 I/O 和所有清理返回。
    let outcome = loop {
        // 首次请求被系统接受后，仅等待退出，不再打断清理阶段的 I/O。
        if let Some(interval) = retry_interval.filter(|_| matches!(interruption, Ok(false))) {
            tokio::select! {
                biased;
                result = &mut receive => break result,
                _ = tokio::time::sleep(interval) => {
                    interruption = interrupt();
                }
            }
        } else {
            break receive.await;
        }
    };
    let mut result =
        outcome.map_err(|_| AppError::internal("File task worker exited unexpectedly"))??;
    if let Err(error) = interruption {
        result.warnings.push(error);
    }
    Ok(result)
}

#[cfg(test)]
mod tests;
