use aether_core::{AppError, Result};
use notify::{RecommendedWatcher, RecursiveMode, Watcher};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::{Arc, Mutex, Weak, mpsc},
};
#[derive(Clone, Debug)]
pub struct WatchInvalidation {
    pub root: PathBuf,
    pub detail: Option<String>,
}
struct Root {
    next: u64,
    listeners: HashMap<u64, mpsc::SyncSender<WatchInvalidation>>,
}
struct Shared {
    watcher: RecommendedWatcher,
    roots: Arc<Mutex<HashMap<PathBuf, Root>>>,
}
#[derive(Clone)]
pub struct WatchService(Arc<Mutex<Shared>>);
pub struct WatchSubscription {
    pub root: PathBuf,
    pub receiver: mpsc::Receiver<WatchInvalidation>,
    id: u64,
    shared: Weak<Mutex<Shared>>,
}

fn register_listener(
    roots: &Mutex<HashMap<PathBuf, Root>>,
    path: &Path,
    listener: mpsc::SyncSender<WatchInvalidation>,
    watch: impl FnOnce() -> Result<()>,
) -> Result<u64> {
    let roots_handle = roots;
    let mut roots = roots_handle
        .lock()
        .map_err(|_| AppError::internal("Watcher roots lock poisoned"))?;
    let needs_watch = !roots.contains_key(path);
    let root = roots.entry(path.into()).or_insert_with(|| Root {
        next: 0,
        listeners: HashMap::new(),
    });
    let id = root.next;
    root.next += 1;
    root.listeners.insert(id, listener);
    // Windows 后端可能同步等待回调线程确认；回调也需要 roots 锁。
    // 先注册监听者可接收 watch 返回前的事件；Shared 锁继续串行化订阅。
    drop(roots);
    if needs_watch && let Err(error) = watch() {
        roots_handle
            .lock()
            .map_err(|_| AppError::internal("Watcher roots lock poisoned"))?
            .remove(path);
        return Err(error);
    }
    Ok(id)
}

impl WatchService {
    pub fn new() -> Result<Self> {
        let roots: Arc<Mutex<HashMap<PathBuf, Root>>> = Arc::new(Mutex::new(HashMap::new()));
        let callback_roots = roots.clone();
        let watcher = notify::recommended_watcher(move |event: notify::Result<notify::Event>| {
            let Ok(roots) = callback_roots.lock() else {
                return;
            };
            for (root, state) in roots.iter() {
                let (changed, detail) = match &event {
                    Ok(event) => (
                        event.need_rescan() || event.paths.iter().any(|p| p.starts_with(root)),
                        None,
                    ),
                    Err(error) => (true, Some(error.to_string())),
                };
                if changed {
                    for tx in state.listeners.values() {
                        let _ = tx.try_send(WatchInvalidation {
                            root: root.clone(),
                            detail: detail.clone(),
                        });
                    }
                }
            }
        })
        .map_err(|e| AppError::internal(e.to_string()))?;
        Ok(Self(Arc::new(Mutex::new(Shared { watcher, roots }))))
    }
    pub fn subscribe(&self, path: &Path) -> Result<WatchSubscription> {
        let (tx, rx) = mpsc::sync_channel(1);
        let mut shared = self
            .0
            .lock()
            .map_err(|_| AppError::internal("Watcher lock poisoned"))?;
        let roots_handle = shared.roots.clone();
        let id = register_listener(&roots_handle, path, tx, || {
            shared
                .watcher
                .watch(path, RecursiveMode::NonRecursive)
                .map_err(|e| AppError::internal(e.to_string()))
        })?;
        Ok(WatchSubscription {
            root: path.into(),
            receiver: rx,
            id,
            shared: Arc::downgrade(&self.0),
        })
    }
}
impl Drop for WatchSubscription {
    fn drop(&mut self) {
        if let Some(shared) = self.shared.upgrade()
            && let Ok(mut shared) = shared.lock()
        {
            let roots_handle = shared.roots.clone();
            if let Ok(mut roots) = roots_handle.lock()
                && let Some(root) = roots.get_mut(&self.root)
            {
                root.listeners.remove(&self.id);
                if root.listeners.is_empty() {
                    roots.remove(&self.root);
                    let _ = shared.watcher.unwatch(&self.root);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registering_a_root_allows_a_synchronous_backend_callback() {
        let roots = Mutex::new(HashMap::new());
        let (tx, rx) = mpsc::sync_channel(1);
        let id = register_listener(&roots, Path::new("directory"), tx, || {
            let callback = roots
                .try_lock()
                .map_err(|_| AppError::internal("Backend callback is blocked by subscription"))?;
            for listener in callback[Path::new("directory")].listeners.values() {
                listener
                    .try_send(WatchInvalidation {
                        root: PathBuf::from("directory"),
                        detail: None,
                    })
                    .unwrap();
            }
            Ok(())
        })
        .unwrap();
        assert_eq!(id, 0);
        assert_eq!(rx.try_recv().unwrap().root, PathBuf::from("directory"));
        assert_eq!(
            roots.lock().unwrap()[Path::new("directory")]
                .listeners
                .len(),
            1
        );
    }

    #[test]
    fn existing_roots_reuse_the_backend_and_failed_registration_has_no_listener() {
        let roots = Mutex::new(HashMap::new());
        let path = Path::new("directory");
        let (tx, _rx) = mpsc::sync_channel(1);
        assert_eq!(
            register_listener(&roots, path, tx.clone(), || Ok(())).unwrap(),
            0
        );
        assert_eq!(
            register_listener(&roots, path, tx.clone(), || panic!(
                "root is already watched"
            ))
            .unwrap(),
            1
        );
        let other = Path::new("other");
        assert!(
            register_listener(&roots, other, tx, || Err(AppError::internal(
                "watch failed"
            )))
            .is_err()
        );
        assert!(!roots.lock().unwrap().contains_key(other));
        assert_eq!(roots.lock().unwrap()[path].listeners.len(), 2);
    }
}
