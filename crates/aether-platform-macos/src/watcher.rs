use aether_core::{AppError, AppErrorKind, Result};
use notify::{RecommendedWatcher, RecursiveMode, Watcher};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::{Arc, Mutex, Weak, mpsc},
    thread,
    time::{Duration, Instant},
};

#[derive(Clone, Debug)]
pub struct WatchInvalidation {
    pub root: PathBuf,
    pub detail: Option<String>,
}
struct Root {
    subscribers: HashMap<u64, mpsc::Sender<WatchInvalidation>>,
}
struct Shared {
    watcher: RecommendedWatcher,
    roots: HashMap<PathBuf, Root>,
    next_id: u64,
}
#[derive(Clone)]
pub struct WatchService(Arc<Mutex<Shared>>);
pub struct WatchSubscription {
    pub root: PathBuf,
    pub receiver: mpsc::Receiver<WatchInvalidation>,
    id: u64,
    shared: Weak<Mutex<Shared>>,
}

impl WatchService {
    // 冒烟测试等待实际后端退订。不能仅凭取消信号判断阻塞线程已经释放订阅。
    #[cfg(feature = "test-support")]
    pub fn subscription_count(&self) -> Option<usize> {
        let shared = self.0.try_lock().ok()?;
        Some(
            shared
                .roots
                .values()
                .map(|root| root.subscribers.len())
                .sum(),
        )
    }

    pub fn new() -> Result<Self> {
        let (tx, rx) = mpsc::channel();
        let watcher = notify::recommended_watcher(move |event| {
            let _ = tx.send(event);
        })
        .map_err(|e| AppError::new(AppErrorKind::Internal, e.to_string()))?;
        let shared = Arc::new(Mutex::new(Shared {
            watcher,
            roots: HashMap::new(),
            next_id: 0,
        }));
        let weak = Arc::downgrade(&shared);
        thread::spawn(move || {
            while let Ok(first) = rx.recv() {
                let start = Instant::now();
                let mut events = vec![first];
                while let Some(remaining) = Duration::from_millis(160).checked_sub(start.elapsed())
                {
                    match rx.recv_timeout(remaining) {
                        Ok(event) => events.push(event),
                        Err(_) => break,
                    }
                }
                let Some(shared) = weak.upgrade() else { break };
                let Ok(mut shared) = shared.lock() else { break };
                for (root, subscription) in &mut shared.roots {
                    let affected =
                        events
                            .iter()
                            .any(|event: &notify::Result<notify::Event>| match event {
                                Ok(e) => {
                                    e.need_rescan()
                                        || e.paths.is_empty()
                                        || e.paths
                                            .iter()
                                            .any(|p| p.starts_with(root) || root.starts_with(p))
                                }
                                Err(_) => true,
                            });
                    if affected {
                        let detail = events
                            .iter()
                            .find_map(|e| e.as_ref().err().map(|e| e.to_string()));
                        let event = WatchInvalidation {
                            root: root.clone(),
                            detail,
                        };
                        subscription
                            .subscribers
                            .retain(|_, tx| tx.send(event.clone()).is_ok());
                    }
                }
            }
        });
        Ok(Self(shared))
    }
    pub fn subscribe(&self, path: &Path) -> Result<WatchSubscription> {
        let root = std::fs::canonicalize(path).map_err(|e| super::io_error(e, path))?;
        let mut shared = self
            .0
            .lock()
            .map_err(|_| AppError::new(AppErrorKind::Internal, "Watcher lock is unavailable"))?;
        if !shared.roots.contains_key(&root) {
            shared
                .watcher
                .watch(&root, RecursiveMode::NonRecursive)
                .map_err(|e| {
                    AppError::new(
                        AppErrorKind::Unsupported,
                        format!("Directory watching is unavailable: {e}"),
                    )
                })?;
            shared.roots.insert(
                root.clone(),
                Root {
                    subscribers: HashMap::new(),
                },
            );
        }
        shared.next_id += 1;
        let id = shared.next_id;
        let (tx, receiver) = mpsc::channel();
        shared
            .roots
            .get_mut(&root)
            .expect("inserted root")
            .subscribers
            .insert(id, tx);
        Ok(WatchSubscription {
            root,
            receiver,
            id,
            shared: Arc::downgrade(&self.0),
        })
    }
}
impl Drop for WatchSubscription {
    fn drop(&mut self) {
        if let Some(shared) = self.shared.upgrade()
            && let Ok(mut shared) = shared.lock()
            && let Some(root) = shared.roots.get_mut(&self.root)
        {
            root.subscribers.remove(&self.id);
            if root.subscribers.is_empty() {
                let _ = shared.watcher.unwatch(&self.root);
                shared.roots.remove(&self.root);
            }
        }
    }
}
