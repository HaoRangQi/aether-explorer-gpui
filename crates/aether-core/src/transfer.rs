use crate::{AppError, AppErrorKind, CancelToken, OperationResult, Progress, Result, TaskState};
mod plugin;
pub use plugin::{PluginTaskResult, PluginTaskSnapshot};
use std::{
    collections::{HashMap, HashSet},
    path::PathBuf,
    sync::{
        Mutex,
        mpsc::{Receiver, SyncSender, sync_channel},
    },
    time::Instant,
};

#[derive(Clone, Debug)]
pub struct TaskSnapshot {
    pub id: String,
    pub title: String,
    pub state: TaskState,
    pub progress: Progress,
    pub result: Option<OperationResult>,
    pub plugin_result: Option<PluginTaskSnapshot>,
    /// 同一张完成表的可选索引；有歧义的目录不妨碍查看原表。
    pub directory: Option<crate::DirectoryResult>,
    /// 仅保存在内存中，不进入可序列化的表格或历史记录。
    pub rename_review: Option<std::sync::Arc<crate::plans::RenameReview>>,
    pub plugin_id: Option<String>,
    pub revision: u64,
    pub paths: Vec<PathBuf>,
    pub cancel_requested_at: Option<Instant>,
    pub finished_at: Option<Instant>,
}
struct Task {
    snapshot: TaskSnapshot,
    cancel: CancelToken,
    last_progress: Instant,
}
#[derive(Default)]
struct Registry {
    tasks: HashMap<String, Task>,
    subscribers: Vec<SyncSender<TaskSnapshot>>,
    revision: u64,
}
#[derive(Default)]
pub struct TransferManager {
    registry: Mutex<Registry>,
}
impl TransferManager {
    pub fn new() -> Self {
        Self::default()
    }
    /// Returns false for an already registered gesture/operation ID, preventing duplicate execution.
    pub fn register(
        &self,
        id: impl Into<String>,
        title: impl Into<String>,
        cancel: CancelToken,
    ) -> bool {
        self.register_with_paths(id, title, Vec::new(), cancel)
    }
    pub fn register_with_paths(
        &self,
        id: impl Into<String>,
        title: impl Into<String>,
        paths: Vec<PathBuf>,
        cancel: CancelToken,
    ) -> bool {
        self.register_task(id.into(), title.into(), paths, cancel, None)
    }
    pub fn register_plugin(
        &self,
        id: impl Into<String>,
        title: impl Into<String>,
        plugin_id: impl Into<String>,
        paths: Vec<PathBuf>,
        cancel: CancelToken,
    ) -> bool {
        self.register_task(
            id.into(),
            title.into(),
            paths,
            cancel,
            Some(plugin_id.into()),
        )
    }
    fn register_task(
        &self,
        id: String,
        title: String,
        paths: Vec<PathBuf>,
        cancel: CancelToken,
        plugin_id: Option<String>,
    ) -> bool {
        let mut registry = self.registry.lock().expect("task registry poisoned");
        if registry.tasks.contains_key(&id) {
            return false;
        }
        registry.revision += 1;
        let snapshot = TaskSnapshot {
            id: id.clone(),
            title,
            state: TaskState::Queued,
            progress: Progress::default(),
            result: None,
            plugin_result: None,
            directory: None,
            rename_review: None,
            plugin_id,
            revision: registry.revision,
            paths,
            cancel_requested_at: None,
            finished_at: None,
        };
        registry.tasks.insert(
            id,
            Task {
                snapshot: snapshot.clone(),
                cancel,
                last_progress: Instant::now(),
            },
        );
        publish(&mut registry, snapshot);
        true
    }
    pub fn start(&self, id: &str) -> Result<()> {
        let mut registry = self
            .registry
            .lock()
            .map_err(|_| AppError::internal("Task registry poisoned"))?;
        let task = registry
            .tasks
            .get_mut(id)
            .ok_or_else(|| AppError::new(AppErrorKind::NotFound, "Task does not exist"))?;
        task.cancel.check()?;
        if task.snapshot.state != TaskState::Queued {
            return Err(AppError::new(
                AppErrorKind::Conflict,
                "Task already started or cancelled",
            ));
        }
        task.snapshot.state = TaskState::Running;
        task.snapshot.revision += 1;
        let snapshot = task.snapshot.clone();
        publish(&mut registry, snapshot);
        Ok(())
    }
    pub fn report(&self, id: &str, mut progress: Progress) {
        let Ok(mut registry) = self.registry.lock() else {
            return;
        };
        let Some(task) = registry.tasks.get_mut(id) else {
            return;
        };
        if task.snapshot.state.is_terminal() {
            return;
        }
        progress.bytes_completed = progress
            .bytes_completed
            .max(task.snapshot.progress.bytes_completed);
        task.snapshot.progress = progress;
        task.snapshot.revision += 1;
        if task.last_progress.elapsed() < std::time::Duration::from_millis(50) {
            return;
        }
        task.last_progress = Instant::now();
        let snapshot = task.snapshot.clone();
        publish(&mut registry, snapshot);
    }
    /// Worker calls this only after it exits its I/O loops and completes cleanup.
    pub fn finish(&self, id: &str, result: OperationResult) {
        let Ok(mut registry) = self.registry.lock() else {
            return;
        };
        let Some(task) = registry.tasks.get_mut(id) else {
            return;
        };
        if task.snapshot.state.is_terminal() || task.snapshot.plugin_id.is_some() {
            return;
        }
        task.snapshot.state = result.state;
        task.snapshot.finished_at = Some(Instant::now());
        task.snapshot.result = Some(result);
        task.snapshot.revision += 1;
        let snapshot = task.snapshot.clone();
        publish(&mut registry, snapshot);
    }
    /// 仅在插件计算与 broker 资源真实清理后调用；不生成文件操作结果。
    pub fn finish_plugin(&self, id: &str, result: PluginTaskResult) -> Result<()> {
        self.finish_plugin_result(id, result, None, None)
    }

    pub fn finish_plugin_table(
        &self,
        id: &str,
        table: aether_plugin_protocol::ipc::TableUpdate,
        directory: Option<crate::DirectoryResult>,
    ) -> Result<()> {
        self.finish_plugin_result(
            id,
            PluginTaskResult {
                state: TaskState::Succeeded,
                table: Some(table),
                error: None,
            },
            None,
            directory,
        )
    }

    pub fn finish_rename(&self, id: &str, review: Box<crate::plans::RenameReview>) -> Result<()> {
        self.finish_plugin_result(
            id,
            PluginTaskResult {
                state: TaskState::Succeeded,
                table: None,
                error: None,
            },
            Some(review.into()),
            None,
        )
    }

    fn finish_plugin_result(
        &self,
        id: &str,
        mut result: PluginTaskResult,
        mut review: Option<std::sync::Arc<crate::plans::RenameReview>>,
        mut directory: Option<crate::DirectoryResult>,
    ) -> Result<()> {
        result.validate()?;
        let mut registry = self
            .registry
            .lock()
            .map_err(|_| AppError::internal("Task registry poisoned"))?;
        let task = registry
            .tasks
            .get_mut(id)
            .ok_or_else(|| AppError::new(AppErrorKind::NotFound, "Task does not exist"))?;
        if task.snapshot.plugin_id.is_none() {
            return Err(AppError::new(
                AppErrorKind::Conflict,
                "Task is not a plugin task",
            ));
        }
        if task.snapshot.state.is_terminal() {
            return Ok(());
        }
        if let Some(r) = &review
            && r.plan.plugin().map(|p| p.plugin_id.as_str()) != task.snapshot.plugin_id.as_deref()
        {
            return Err(AppError::new(
                AppErrorKind::Conflict,
                "Rename proposal belongs to a different plugin",
            ));
        }
        // 最后一次授权检查与交付之间仍可能收到停止请求。只读结果不能抢在取消后发布。
        if task.snapshot.state == TaskState::Cancelling && result.state == TaskState::Succeeded {
            result.state = TaskState::Cancelled;
            result.table = None;
            directory = None;
            review = None;
        }
        task.snapshot.rename_review = review;
        task.snapshot.directory = directory;
        task.snapshot.state = result.state;
        task.snapshot.finished_at = Some(Instant::now());
        task.snapshot.plugin_result = Some(result.into());
        task.snapshot.revision += 1;
        let snapshot = task.snapshot.clone();
        publish(&mut registry, snapshot);
        Ok(())
    }
    pub fn cancel(&self, id: &str) -> Result<TaskState> {
        let mut registry = self
            .registry
            .lock()
            .map_err(|_| AppError::internal("Task registry poisoned"))?;
        let task = registry
            .tasks
            .get_mut(id)
            .ok_or_else(|| AppError::new(AppErrorKind::NotFound, "Task does not exist"))?;
        if !task.snapshot.state.is_terminal() && task.snapshot.state != TaskState::Cancelling {
            task.cancel.cancel();
            task.snapshot.cancel_requested_at = Some(Instant::now());
            if task.snapshot.state == TaskState::Queued {
                task.snapshot.state = TaskState::Cancelled;
                task.snapshot.finished_at = Some(Instant::now());
                if task.snapshot.plugin_id.is_some() {
                    task.snapshot.plugin_result = Some(PluginTaskSnapshot {
                        state: TaskState::Cancelled,
                        table: None,
                        error: None,
                    });
                } else {
                    task.snapshot.result = Some(OperationResult {
                        operation_id: task.snapshot.id.clone(),
                        state: TaskState::Cancelled,
                        effects: Vec::new(),
                        warnings: Vec::new(),
                    });
                }
            } else {
                task.snapshot.state = TaskState::Cancelling;
            }
            task.snapshot.revision += 1;
        }
        let snapshot = task.snapshot.clone();
        let state = snapshot.state;
        publish(&mut registry, snapshot);
        Ok(state)
    }
    pub fn cancel_all(&self) -> Vec<(String, Result<TaskState>)> {
        let ids: Vec<_> = self
            .snapshot()
            .into_iter()
            .filter(|t| !t.state.is_terminal())
            .map(|t| t.id)
            .collect();
        ids.into_iter()
            .map(|id| {
                let result = self.cancel(&id);
                (id, result)
            })
            .collect()
    }
    /// 状态栏只要计数，不复制历史任务、路径和结果，也不按 ID 排序。
    pub fn active_count(&self) -> usize {
        self.registry
            .lock()
            .expect("Task registry poisoned")
            .tasks
            .values()
            .filter(|task| !task.snapshot.state.is_terminal())
            .count()
    }
    pub fn snapshot(&self) -> Vec<TaskSnapshot> {
        self.matching_tasks(|_| true)
    }

    /// 每个窗口独立消费终态。插件计算没有文件副作用，不应触发目录重读。
    pub fn finished_file_tasks(&self, seen: &HashSet<String>) -> Vec<TaskSnapshot> {
        self.matching_tasks(|t| {
            t.plugin_id.is_none() && t.state.is_terminal() && !seen.contains(&t.id)
        })
    }

    fn matching_tasks(&self, keep: impl Fn(&TaskSnapshot) -> bool) -> Vec<TaskSnapshot> {
        let mut values: Vec<_> = self
            .registry
            .lock()
            .expect("Task registry poisoned")
            .tasks
            .values()
            .filter(|t| keep(&t.snapshot))
            .map(|t| t.snapshot.clone())
            .collect();
        values.sort_by(|a, b| a.id.cmp(&b.id));
        values
    }
    pub fn task(&self, id: &str) -> Option<TaskSnapshot> {
        self.registry
            .lock()
            .ok()?
            .tasks
            .get(id)
            .map(|t| t.snapshot.clone())
    }
    pub fn subscribe(&self) -> (Vec<TaskSnapshot>, Receiver<TaskSnapshot>) {
        let mut registry = self.registry.lock().expect("Task registry poisoned");
        let (tx, rx) = sync_channel(8);
        let snapshot = registry
            .tasks
            .values()
            .map(|t| t.snapshot.clone())
            .collect();
        registry.subscribers.push(tx);
        (snapshot, rx)
    }
    pub fn clear_finished(&self) {
        if let Ok(mut registry) = self.registry.lock() {
            registry
                .tasks
                .retain(|_, t| !t.snapshot.state.is_terminal());
        }
    }
}
fn publish(registry: &mut Registry, snapshot: TaskSnapshot) {
    registry
        .subscribers
        .retain(|sender| match sender.try_send(snapshot.clone()) {
            Ok(()) | Err(std::sync::mpsc::TrySendError::Full(_)) => true,
            Err(std::sync::mpsc::TrySendError::Disconnected(_)) => false,
        });
}
