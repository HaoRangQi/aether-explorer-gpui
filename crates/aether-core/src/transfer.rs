use crate::{AppError, AppErrorKind, CancelToken, OperationResult, Progress, Result, TaskState};
use std::{
    collections::HashMap,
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
    pub revision: u64,
    pub paths: Vec<PathBuf>,
    pub cancel_requested_at: Option<Instant>,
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
        let mut registry = self.registry.lock().expect("task registry poisoned");
        let id = id.into();
        if registry.tasks.contains_key(&id) {
            return false;
        }
        registry.revision += 1;
        let snapshot = TaskSnapshot {
            id: id.clone(),
            title: title.into(),
            state: TaskState::Queued,
            progress: Progress::default(),
            result: None,
            revision: registry.revision,
            paths,
            cancel_requested_at: None,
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
        if task.snapshot.state.is_terminal() {
            return;
        }
        task.snapshot.state = result.state;
        task.snapshot.result = Some(result);
        task.snapshot.revision += 1;
        let snapshot = task.snapshot.clone();
        publish(&mut registry, snapshot);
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
                task.snapshot.result = Some(OperationResult {
                    operation_id: task.snapshot.id.clone(),
                    state: TaskState::Cancelled,
                    effects: Vec::new(),
                    warnings: Vec::new(),
                });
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
    pub fn snapshot(&self) -> Vec<TaskSnapshot> {
        let registry = self.registry.lock().expect("Task registry poisoned");
        let mut values: Vec<_> = registry
            .tasks
            .values()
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
