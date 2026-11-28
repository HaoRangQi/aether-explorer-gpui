use super::AppServices;
use aether_core::{CancelToken, OperationContext, OperationResult, TaskState};
use std::sync::Arc;

impl AppServices {
    /// A single queue and cancellation registry owns every file-changing UI path.
    pub fn submit_task(
        self: &Arc<Self>,
        id: String,
        title: impl Into<String>,
        work: impl FnOnce(&OperationContext) -> aether_core::Result<OperationResult> + Send + 'static,
    ) -> aether_core::Result<bool> {
        if aether_platform_macos::updater::installation_pending() {
            return Err(aether_core::AppError::new(
                aether_core::AppErrorKind::Busy,
                "An update is about to install. Please wait.",
            ));
        }
        let cancel = CancelToken::new();
        if !self.tasks.register(&id, title, cancel.clone()) {
            return Ok(false);
        }
        let services = self.clone();
        self.runtime.spawn(async move {
            let outcome = match services.operation_slots.clone().acquire_owned().await {
                Ok(_permit) => {
                    if let Err(error) = services.tasks.start(&id) {
                        Err(error)
                    } else {
                        let _ = services.task_events.send(());
                        let progress_services = services.clone();
                        let progress_id = id.clone();
                        let context = OperationContext {
                            cancel,
                            progress: Some(Arc::new(move |progress| {
                                progress_services.tasks.report(&progress_id, progress);
                                let _ = progress_services.task_events.send(());
                            })),
                        };
                        tokio::task::spawn_blocking(move || work(&context))
                            .await
                            .map_err(|error| aether_core::AppError::internal(error.to_string()))
                            .and_then(|result| result)
                    }
                }
                Err(error) => Err(aether_core::AppError::internal(error.to_string())),
            };
            let result = outcome.unwrap_or_else(|error| OperationResult {
                operation_id: id.clone(),
                state: if error.kind == aether_core::AppErrorKind::Cancelled {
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
}
