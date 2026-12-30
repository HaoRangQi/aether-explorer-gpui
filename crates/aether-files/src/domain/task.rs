use super::{AppError, AppErrorKind, FileEntry, Result};
use serde::{Deserialize, Serialize};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

#[derive(Debug, Default)]
struct Cancellation {
    requested: AtomicBool,
    notify: tokio::sync::Notify,
}
#[derive(Clone, Debug, Default)]
pub struct CancelToken(Arc<Cancellation>);
impl CancelToken {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn cancel(&self) {
        if !self.0.requested.swap(true, Ordering::AcqRel) {
            self.0.notify.notify_waiters();
        }
    }
    pub fn is_cancelled(&self) -> bool {
        self.0.requested.load(Ordering::Acquire)
    }
    /// 排队和控制任务可直接被取消唤醒，不依赖文件 I/O 释放执行槽位。
    pub async fn cancelled(&self) {
        loop {
            let notified = self.0.notify.notified();
            tokio::pin!(notified);
            notified.as_mut().enable();
            if self.is_cancelled() {
                return;
            }
            notified.await;
        }
    }
    pub fn check(&self) -> Result<()> {
        if self.is_cancelled() {
            Err(AppError::new(
                AppErrorKind::Cancelled,
                "Operation cancelled",
            ))
        } else {
            Ok(())
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct RequestScope {
    pub tab_id: u64,
    pub pane_id: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct RequestKey {
    pub tab_id: u64,
    pub pane_id: u64,
    pub generation: u64,
}
#[derive(Clone, Debug)]
pub enum DirectoryEvent {
    Batch {
        request: RequestKey,
        entries: Vec<FileEntry>,
    },
    Finished {
        request: RequestKey,
        total: usize,
        warnings: Vec<AppError>,
    },
    Failed {
        request: RequestKey,
        error: AppError,
    },
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TaskState {
    Queued,
    Running,
    Cancelling,
    Cancelled,
    Succeeded,
    Partial,
    Failed,
}
impl TaskState {
    pub fn is_terminal(self) -> bool {
        matches!(
            self,
            Self::Cancelled | Self::Succeeded | Self::Partial | Self::Failed
        )
    }
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Progress {
    pub bytes_completed: u64,
    pub bytes_total: Option<u64>,
    pub items_completed: usize,
    pub items_total: Option<usize>,
    pub phase: String,
}
#[derive(Clone, Default)]
pub struct OperationContext {
    pub cancel: CancelToken,
    pub progress: Option<Arc<dyn Fn(Progress) + Send + Sync>>,
}
impl OperationContext {
    pub fn new(cancel: CancelToken) -> Self {
        Self {
            cancel,
            progress: None,
        }
    }
    pub fn report(&self, progress: Progress) {
        if let Some(sink) = &self.progress {
            sink(progress)
        }
    }
}
