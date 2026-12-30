//! 列表的分支不创建 Pane。每次展开拥有独立取消令牌，折叠后旧回调不可复用。
use super::*;
use crate::state::{
    directory_entries::DirectoryEntries,
    list_tree::{Contents, Notice, same_entry},
};
use aether_core::{CancelToken, DirectoryEvent, ObjectIdentity};
use std::path::Path;

#[cfg(target_os = "macos")]
fn excluded(path: &Path) -> bool {
    path.starts_with("/Volumes")
        || path.components().any(|part| {
            matches!(
                part.as_os_str().to_str(),
                Some(".Trash" | ".Trashes" | "Mobile Documents" | "CloudStorage" | "iCloud Drive")
            )
        })
}

#[cfg(target_os = "macos")]
fn eligible(path: &Path, id: &ObjectIdentity) -> bool {
    if excluded(path) || id.kind != aether_core::FileKind::Directory {
        return false;
    }
    let Some(parent) = path.parent() else {
        return false;
    };
    if !ObjectIdentity::read(parent).is_ok_and(|p| p.device == id.device && p.kind == id.kind)
        || !ObjectIdentity::read(path).is_ok_and(|current| id.same_object(&current))
    {
        return false;
    }
    // /var、/tmp 是系统别名；不沿用户创建的链接展开。
    let expected = if path.starts_with("/var") || path.starts_with("/tmp") {
        Path::new("/private").join(path.strip_prefix("/").unwrap())
    } else {
        path.to_owned()
    };
    if !std::fs::canonicalize(path).is_ok_and(|real| real == expected && !excluded(&real)) {
        return false;
    }
    aether_platform::volumes::plain_local_folder(parent)
        && aether_platform::volumes::plain_local_folder(path)
}

#[cfg(windows)]
fn eligible(path: &Path, id: &ObjectIdentity) -> bool {
    if id.kind != aether_core::FileKind::Directory
        || !aether_platform::volumes::plain_local_folder(path)
    {
        return false;
    }
    path.parent().is_some_and(|parent| {
        ObjectIdentity::read(parent).is_ok_and(|p| p.device == id.device && p.kind == id.kind)
    }) && ObjectIdentity::read(path).is_ok_and(|current| id.same_object(&current))
}

#[cfg(all(test, windows))]
#[::core::prelude::v1::test]
fn list_tree_accepts_only_a_matching_directory_on_a_fixed_drive() {
    let tmp = tempfile::tempdir().unwrap();
    let folder = tmp.path().join("folder");
    std::fs::create_dir(&folder).unwrap();
    let id = ObjectIdentity::read(&folder).unwrap();
    assert!(eligible(&folder, &id));
    assert!(!eligible(
        &folder,
        &ObjectIdentity::read(tmp.path()).unwrap()
    ));
    std::fs::rename(&folder, tmp.path().join("previous")).unwrap();
    std::fs::create_dir(&folder).unwrap();
    assert!(!eligible(&folder, &id));
}

#[cfg(all(test, target_os = "macos"))]
#[::core::prelude::v1::test]
fn list_tree_expansion_is_limited_to_ordinary_local_directories() {
    let tmp = tempfile::tempdir().unwrap();
    for name in [
        "folder",
        "App.app",
        ".Trash",
        "Mobile Documents",
        "CloudStorage",
    ] {
        let path = tmp.path().join(name);
        std::fs::create_dir(&path).unwrap();
        let id = ObjectIdentity::read(&path).unwrap();
        assert_eq!(eligible(&path, &id), name == "folder", "{name}");
    }
    let link = tmp.path().join("loop");
    std::os::unix::fs::symlink(tmp.path(), &link).unwrap();
    assert!(!eligible(&link, &ObjectIdentity::read(&link).unwrap()));
    assert!(excluded(Path::new("/Volumes/NAS/contracts")));
    assert!(!eligible(
        &tmp.path().join("folder"),
        &ObjectIdentity::read(tmp.path()).unwrap()
    ));
}

type Update = (Contents, Option<Notice>);

struct BranchRead {
    request: RequestKey,
    folder: FileEntry,
    cancel: CancelToken,
    sort: projection::Sort,
    descending: bool,
    hidden: bool,
    store: Arc<aether_core::Store>,
    sender: tokio::sync::mpsc::Sender<Update>,
}

impl BranchRead {
    fn valid(&self) -> bool {
        !self.cancel.is_cancelled()
            && self
                .folder
                .identity
                .as_ref()
                .is_some_and(|id| eligible(&self.folder.path, id))
    }

    // 先呈现一块可浏览的首屏，再一次性交付后台排好序的分块快照。刷新不以首屏覆盖旧子树。
    fn scan(&self, mut preview: bool, watched: bool) -> Option<Update> {
        use crate::state::directory_delivery::UI_SLICE_LIMIT;
        let mut entries = DirectoryEntries::default();
        let mut notice = (!watched).then_some(Notice::Unwatched);
        aether_core::fs::scan_local_directory(
            &self.folder.path,
            self.hidden,
            self.request,
            &self.cancel,
            |event| {
                match event {
                    DirectoryEvent::Batch { entries: batch, .. } => {
                        entries.extend(batch);
                        if preview && entries.len() >= UI_SLICE_LIMIT {
                            preview = false;
                            let first = Contents {
                                entries: DirectoryEntries::from(
                                    entries
                                        .iter()
                                        .take(UI_SLICE_LIMIT)
                                        .cloned()
                                        .collect::<Vec<_>>(),
                                ),
                                order: (0..UI_SLICE_LIMIT).collect(),
                            };
                            if !self.valid()
                                || self
                                    .sender
                                    .blocking_send((first, Some(Notice::Loading)))
                                    .is_err()
                            {
                                return false;
                            }
                        }
                    }
                    DirectoryEvent::Finished { warnings, .. } if !warnings.is_empty() => {
                        notice = Some(Notice::Partial)
                    }
                    _ => {}
                }
                !self.cancel.is_cancelled()
            },
        )
        .ok()?;
        if !self.valid() {
            return None;
        }
        let mut metadata = projection::ProjectionMetadata::default();
        if self.sort == projection::Sort::Tags {
            metadata.tags = self.store.tag_assignments().ok()?;
        }
        let order = projection::project_directory_entries(
            &entries,
            "",
            self.sort,
            self.descending,
            projection::Group::None,
            &metadata,
        )
        .indices;
        Some((Contents { entries, order }, notice))
    }

    async fn run(
        self: Arc<Self>,
        slots: Arc<tokio::sync::Semaphore>,
        watcher: aether_platform::watcher::WatchService,
        mut preview: bool,
    ) {
        let mut subscription = None;
        loop {
            let permit = tokio::select! {
                _ = self.cancel.cancelled() => return,
                permit = slots.clone().acquire_owned() => match permit {Ok(p) => p,Err(_) => return},
            };
            let reader = self.clone();
            let watcher = watcher.clone();
            let read = tokio::task::spawn_blocking(move || {
                let _permit = permit;
                if !reader.valid() {
                    return None;
                }
                let watch = subscription.or_else(|| watcher.subscribe(&reader.folder.path).ok());
                let result = reader.scan(preview, watch.is_some())?;
                Some((watch, result))
            })
            .await;
            let Ok(Some((watch, update))) = read else {
                let _ = self
                    .sender
                    .send((Contents::default(), Some(Notice::Failed)))
                    .await;
                return;
            };
            if self.sender.send(update).await.is_err() {
                return;
            }
            let Some(watch) = watch else {
                return;
            };
            // 底层订阅共享。等待时释放读取槽，合并扫描期间收到的事件，最多补一次尾刷。
            loop {
                tokio::select! {
                    _ = self.cancel.cancelled() => return,
                    _ = tokio::time::sleep(std::time::Duration::from_millis(180)) => {}
                }
                match watch.receiver.try_recv() {
                    Ok(event) if event.detail.is_none() => {
                        while watch.receiver.try_recv().is_ok() {}
                        break;
                    }
                    Err(std::sync::mpsc::TryRecvError::Empty) => continue,
                    _ => {
                        let _ = self
                            .sender
                            .send((Contents::default(), Some(Notice::Failed)))
                            .await;
                        return;
                    }
                }
            }
            subscription = Some(watch);
            preview = false;
        }
    }
}

impl Explorer {
    pub(crate) fn sync_tree(&mut self, index: usize, cx: &mut Context<Self>) {
        if !self.tab().tree_enabled(index) {
            let pane = &mut self.tab_mut().panes[index];
            if pane.tree.options.is_some() || !pane.tree.roots.is_empty() {
                pane.tree = Default::default();
                self.pointer.marquee = None;
            }
            return;
        }
        let browser = self.tab().browser_for(index);
        let options = (
            browser.sort,
            browser.descending,
            self.settings.bool("showHiddenFiles"),
        );
        let tree = &mut self.tab_mut().panes[index].tree;
        if tree.options == Some(options) {
            return;
        }
        tree.options = Some(options);
        let mut jobs = Vec::new();
        tree.roots.refresh(&mut jobs);
        for (folder, cancel) in jobs {
            self.read_branch(index, folder, cancel, cx);
        }
    }

    // 只批量检查即将显示的目录；渲染和滚动不执行文件系统调用。
    pub(crate) fn probe_tree(
        &mut self,
        index: usize,
        range: std::ops::Range<usize>,
        cx: &mut Context<Self>,
    ) {
        if !self.tab().tree_enabled(index) {
            return;
        }
        let tab_id = self.tab().id;
        let pane = &mut self.tab_mut().panes[index];
        let pane_id = pane.id;
        let candidates = range
            .filter_map(|i| {
                let e = pane.list_entry(i)?;
                if !e.is_dir || e.is_symlink || !e.capabilities.read_children {
                    return None;
                }
                #[cfg(target_os = "macos")]
                if excluded(&e.path) {
                    return None;
                }
                let id = e.identity.as_ref()?;
                if pane
                    .tree
                    .probes
                    .get(&e.path)
                    .is_some_and(|(old, _)| old.same_object(id))
                {
                    return None;
                }
                Some((e.path.clone(), id.clone()))
            })
            .collect::<Vec<_>>();
        if candidates.is_empty() {
            return;
        }
        for (path, id) in &candidates {
            pane.tree.probes.insert(path.clone(), (id.clone(), false));
        }
        self.job(
            move || {
                Ok(candidates
                    .into_iter()
                    .map(|(path, id)| {
                        let allowed = eligible(&path, &id);
                        (path, id, allowed)
                    })
                    .collect::<Vec<_>>())
            },
            move |this, result, _| {
                // 整窗合并后，异步结果可能晚于源窗口的最后一个标签移出。
                let Some(pane) = this
                    .tabs
                    .get_mut(this.active_tab)
                    .filter(|tab| tab.id == tab_id)
                    .and_then(|tab| tab.panes.iter_mut().find(|p| p.id == pane_id))
                else {
                    return;
                };
                for (path, id, allowed) in result.unwrap_or_default() {
                    if let Some((current, ok)) = pane.tree.probes.get_mut(&path)
                        && current.same_object(&id)
                    {
                        *ok = allowed;
                    }
                }
            },
            cx,
        );
    }

    pub(crate) fn toggle_branch(
        &mut self,
        index: usize,
        entry: &FileEntry,
        retry: bool,
        cx: &mut Context<Self>,
    ) {
        if !self.tab().tree_enabled(index) {
            return;
        }
        self.pointer.marquee = None;
        self.press_directory_click();
        let pane = &mut self.tab_mut().panes[index];
        if !pane.tree.expandable(entry) {
            return;
        }
        if pane.tree.roots.branch(&entry.path).is_some() {
            pane.tree.collapse(entry);
            cx.notify();
            if !retry {
                return;
            }
        }
        if let Some(cancel) = pane.expand(entry) {
            self.read_branch(index, entry.clone(), cancel, cx);
            cx.notify();
        }
    }

    fn read_branch(
        &self,
        index: usize,
        entry: FileEntry,
        cancel: CancelToken,
        cx: &mut Context<Self>,
    ) {
        let pane = &self.tab().panes[index];
        let request = RequestKey {
            tab_id: self.tab().id,
            pane_id: pane.id,
            generation: pane.generation,
        };
        let Some((sort, descending, hidden)) = pane.tree.options else {
            return;
        };
        let preview = pane
            .tree
            .roots
            .branch(&entry.path)
            .is_some_and(|b| b.contents.order.is_empty());
        let (sender, mut receiver) = tokio::sync::mpsc::channel(2);
        let read = Arc::new(BranchRead {
            request,
            folder: entry.clone(),
            cancel: cancel.clone(),
            sort,
            descending,
            hidden,
            store: self.services.store.clone(),
            sender,
        });
        self.services.runtime.spawn(read.run(
            self.services.directory_slots.clone(),
            self.services.watcher.clone(),
            preview,
        ));
        cx.spawn(async move |this, cx| {
            while let Some((contents, notice)) = receiver.recv().await {
                if this
                    .update(cx, |this, cx| {
                        if cancel.is_cancelled()
                            || this
                                .tabs
                                .get(this.active_tab)
                                .is_none_or(|tab| tab.id != request.tab_id)
                        {
                            return false;
                        }
                        let Some(index) = this
                            .tab()
                            .panes
                            .iter()
                            .position(|p| p.id == request.pane_id)
                        else {
                            return false;
                        };
                        if !this.tab().tree_enabled(index) {
                            return false;
                        }
                        let pane = &mut this.tab_mut().panes[index];
                        let anchor = pane.scroll_anchor();
                        let focused = pane.browsed().cloned();
                        let Some(branch) = pane.tree.roots.branch_mut(&entry.path) else {
                            return false;
                        };
                        if !same_entry(&branch.folder, &entry) {
                            return false;
                        }
                        branch.replace(contents, notice);
                        if let Some(focused) = focused
                            && !pane.browsed().is_some_and(|e| same_entry(e, &focused))
                        {
                            pane.tree.focus = None;
                        }
                        if pane.pending_anchor.is_none() {
                            pane.pending_anchor = anchor;
                            pane.restore_scroll_anchor();
                        }
                        this.pointer.marquee = None;
                        cx.notify();
                        true
                    })
                    .ok()
                    != Some(true)
                {
                    break;
                }
            }
        })
        .detach();
    }
}
