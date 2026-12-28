use super::AppServices;
use aether_core::{
    AppError, AppErrorKind, CancelToken, OperationContext, TaskState, transfer::PluginTaskResult,
};
use aether_plugin_runtime::invocation::{CommandOutput, Invocation};
use std::sync::Arc;

impl AppServices {
    pub fn submit_plugin(
        self: &Arc<Self>,
        invocation: Invocation,
        title: String,
        paths: Vec<std::path::PathBuf>,
    ) -> aether_core::Result<String> {
        let id = uuid::Uuid::new_v4().to_string();
        let cancel = CancelToken::new();
        if !self.tasks.register_plugin(
            &id,
            title,
            invocation.plugin_id.clone(),
            paths,
            cancel.clone(),
        ) {
            return Err(AppError::new(
                AppErrorKind::Conflict,
                "Plugin task ID is already registered",
            ));
        }
        let services = self.clone();
        let task_id = id.clone();
        self.runtime.spawn(async move {
            let tasks = services.tasks.clone();
            let events = services.task_events.clone();
            let report_id = task_id.clone();
            let context = OperationContext { cancel: cancel.clone(), progress: Some(Arc::new(move |progress| {
                tasks.report(&report_id, progress);
                let _ = events.send(());
            })) };
            let result = if let Err(error) = services.tasks.start(&task_id) { Err(error) } else {
                let _ = services.task_events.send(());
                let plugins = services.plugins.clone();
                let (send, mut receive) = tokio::sync::oneshot::channel();
                match std::thread::Builder::new().name("aether-plugin-task".into()).spawn(move || {
                    let result = plugins.run_command(invocation, &context);
                    let _ = send.send(result);
                }) {
                    Err(error) => Err(AppError::internal(error.to_string())),
                    Ok(worker) => {
                        tokio::select! {
                            result = &mut receive => result.unwrap_or_else(|_| Err(AppError::internal("Plugin task worker exited unexpectedly"))),
                            _ = cancel.cancelled() => {
                                let _ = aether_platform::task_io::cancel(&worker);
                                receive.await.unwrap_or_else(|_| Err(AppError::internal("Plugin task worker exited unexpectedly")))
                            }
                        }
                    }
                }
            };
            let finished = match result {
                Ok(CommandOutput::Rename(review)) => services.tasks.finish_rename(&task_id, review),
                Ok(CommandOutput::Table(table)) => services.tasks.finish_plugin(&task_id, PluginTaskResult { state: TaskState::Succeeded, table: Some(table), error: None }),
                Err(error) => services.tasks.finish_plugin(&task_id, PluginTaskResult { state: if error.kind == AppErrorKind::Cancelled { TaskState::Cancelled } else { TaskState::Failed }, table: None, error: Some(error) }),
            };
            if let Err(error)=finished {
                let _=services.tasks.finish_plugin(&task_id,PluginTaskResult{state:TaskState::Failed,table:None,error:Some(error)});
            }
            let _ = services.task_events.send(());
        });
        let _ = self.task_events.send(());
        Ok(id)
    }
}
