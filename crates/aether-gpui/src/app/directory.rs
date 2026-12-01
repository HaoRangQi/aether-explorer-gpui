//! Directory listings and their projections commit as a coherent snapshot.
use super::*;

impl Explorer {
    #[cfg(feature = "visual-test")]
    pub(crate) fn directory_event_for_test(
        &mut self,
        event: aether_core::DirectoryEvent,
        cx: &mut Context<Self>,
    ) {
        self.receive_directory_event(event, cx);
    }
    pub fn load_active(&mut self, cx: &mut Context<Self>) {
        let index = self.tab().active_pane;
        self.load_pane(index, cx);
    }
    pub fn load_pane(&mut self, pane_index: usize, cx: &mut Context<Self>) {
        self.load_pane_contents(pane_index, false, cx);
    }
    pub(crate) fn load_pane_contents(
        &mut self,
        pane_index: usize,
        preserve: bool,
        cx: &mut Context<Self>,
    ) {
        let tab = self.tab_mut();
        let tab_id = tab.id;
        let pane = &mut tab.panes[pane_index];
        let request = pane.begin(tab_id);
        let location = pane.location.clone();
        let cancel = pane.cancel.clone();
        let reveal_hidden = pane.reveal_hidden;
        if preserve {
            pane.pending_anchor = pane.scroll_anchor();
        } else {
            pane.entries = Arc::new(Vec::new());
            pane.projected = Default::default();
        }
        let hidden = self.settings.bool("showHiddenFiles") || reveal_hidden;
        let store = self.services.store.clone();
        let remote_service = self.services.remote.clone();
        let semaphore = self.services.directory_slots.clone();
        let services = self.services.clone();
        if let Location::Local(path) = &location {
            self.ensure_watcher(pane_index, path.clone(), cx);
            if !preserve {
                self.load_local_stream(path.clone(), hidden, request, cancel, cx);
                return;
            }
        }
        let task = services.runtime.spawn(async move {
            let _permit = semaphore.acquire_owned().await.map_err(|e| e.to_string())?;
            tokio::task::spawn_blocking(move || match location {
                Location::Local(path) => aether_core::fs::list_directory(&path, hidden, &cancel)
                    .map_err(|e| e.to_string()),
                Location::Collection(collection) => {
                    let locations = store
                        .list_collection(&collection)
                        .map_err(|e| e.to_string())?;
                    let mut entries = Vec::new();
                    for location in locations {
                        cancel.check().map_err(|e| e.to_string())?;
                        if let Location::Local(path) = location
                            && let Ok(entry) = FileEntry::from_path(&path)
                        {
                            entries.push(entry);
                        }
                    }
                    Ok(entries)
                }
                Location::Remote { connection, path } => {
                    let remote = remote_service;
                    let config = remote
                        .connections()
                        .map_err(|e| e.to_string())?
                        .into_iter()
                        .find(|c| c.id == connection.0)
                        .ok_or("连接配置不存在".to_string())?;
                    remote
                        .list(&config, &path, hidden, &cancel)
                        .map(|rows| {
                            rows.into_iter()
                                .map(|row| row.into_file_entry(&connection.0))
                                .collect()
                        })
                        .map_err(|e| e.to_string())
                }
            })
            .await
            .map_err(|e| e.to_string())?
        });
        cx.spawn(async move |this, cx| {
            let result = task.await.map_err(|e| e.to_string()).and_then(|x| x);
            let _ = this.update(cx, |this, cx| this.receive_directory(request, result, cx));
        })
        .detach();
        cx.notify();
    }
    pub(crate) fn ensure_watcher(&mut self, index: usize, path: PathBuf, cx: &mut Context<Self>) {
        if self.tab().panes[index].watching {
            return;
        }
        let tab_id = self.tab().id;
        let pane = &mut self.tab_mut().panes[index];
        pane.watching = true;
        let pane_id = pane.id;
        let cancel = pane.watcher_cancel.clone();
        let receiver_cancel = cancel.clone();
        let watcher = self.services.watcher.clone();
        let (sender, mut receiver) = tokio::sync::mpsc::channel(1);
        let watched_path = path.clone();
        self.services.runtime.spawn_blocking(move || {
            let subscription = match watcher.subscribe(&path) {
                Ok(subscription) => subscription,
                Err(error) => {
                    let _ = sender.blocking_send(Some(error.to_string()));
                    return;
                }
            };
            while !cancel.is_cancelled() {
                match subscription
                    .receiver
                    .recv_timeout(std::time::Duration::from_millis(250))
                {
                    Ok(event) => {
                        let _ = sender.try_send(event.detail);
                    }
                    Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
                    Err(_) => break,
                }
            }
        });
        cx.spawn(async move |this, cx| {
            while let Some(error) = receiver.recv().await {
                if this
                    .update(cx, |this, cx| {
                        if receiver_cancel.is_cancelled() {
                            return false;
                        }
                        let Some(tab_index) = this.tabs.iter().position(|tab| tab.id == tab_id)
                        else {
                            return false;
                        };
                        let Some(pane_index) = this.tabs[tab_index].panes.iter().position(|pane| {
                            pane.id == pane_id
                                && pane.location == Location::Local(watched_path.clone())
                        }) else {
                            return false;
                        };
                        if let Some(error) = error {
                            this.error = Some(error);
                            cx.notify();
                            return false;
                        }
                        if this.active_tab == tab_index {
                            this.load_pane_contents(pane_index, true, cx);
                        }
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
    pub fn activate_tab(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        if index >= self.tabs.len() {
            return;
        }
        crate::state::tab_transfer::suspend(self.tab_mut());
        self.active_tab = index;
        self.resume_tab(window, cx);
    }
    fn load_local_stream(
        &self,
        path: PathBuf,
        hidden: bool,
        request: RequestKey,
        cancel: aether_core::CancelToken,
        cx: &mut Context<Self>,
    ) {
        let (sender, mut receiver) = tokio::sync::mpsc::channel(8);
        let semaphore = self.services.directory_slots.clone();
        self.services.runtime.spawn(async move {
            let Ok(_permit) = semaphore.acquire_owned().await else {
                return;
            };
            let _ = tokio::task::spawn_blocking(move || {
                aether_core::fs::scan_local_directory(&path, hidden, request, &cancel, |event| {
                    sender.blocking_send(event).is_ok()
                })
            })
            .await;
        });
        cx.spawn(async move |this, cx| {
            while let Some(event) = receiver.recv().await {
                if this
                    .update(cx, |this, cx| this.receive_directory_event(event, cx))
                    .ok()
                    != Some(true)
                {
                    break;
                }
            }
        })
        .detach();
    }
    fn receive_directory_event(
        &mut self,
        event: aether_core::DirectoryEvent,
        cx: &mut Context<Self>,
    ) -> bool {
        use aether_core::DirectoryEvent;
        let request = match &event {
            DirectoryEvent::Batch { request, .. }
            | DirectoryEvent::Finished { request, .. }
            | DirectoryEvent::Failed { request, .. } => *request,
        };
        let Some(tab) = self.tabs.iter_mut().find(|tab| tab.accepts(request)) else {
            return false;
        };
        let pane = tab
            .panes
            .iter_mut()
            .find(|pane| pane.id == request.pane_id)
            .unwrap();
        let mut project = false;
        match event {
            DirectoryEvent::Batch { entries, .. } => {
                let start = pane.entries.len();
                let query = tab.query.to_lowercase();
                Arc::make_mut(&mut pane.entries).extend(entries);
                for index in start..pane.entries.len() {
                    let entry = &pane.entries[index];
                    pane.projected.category_counts.add(entry);
                    if entry.display_name.to_lowercase().contains(&query)
                        && pane
                            .category_filter
                            .is_none_or(|filter| filter.matches(entry))
                    {
                        pane.projected
                            .alternating_rows
                            .push(pane.projected.indices.len() % 2 == 1);
                        pane.projected.rows.push(projection::Row::Entry(index));
                        pane.projected.indices.push(index);
                        pane.projected.keys.push(entry.key.clone());
                    }
                }
            }
            DirectoryEvent::Finished { warnings, .. } => {
                pane.loading = if warnings.is_empty() {
                    LoadState::Ready
                } else {
                    LoadState::Partial(
                        warnings
                            .iter()
                            .map(ToString::to_string)
                            .collect::<Vec<_>>()
                            .join("；"),
                    )
                };
                project = true;
            }
            DirectoryEvent::Failed { error, .. } => {
                pane.loading = if pane.entries.is_empty() {
                    LoadState::Failed(error.to_string())
                } else {
                    LoadState::Partial(error.to_string())
                };
                project = true;
            }
        }
        if project {
            self.reproject_key(request, cx);
        }
        cx.notify();
        true
    }
    pub(crate) fn receive_directory(
        &mut self,
        request: RequestKey,
        result: Result<Vec<FileEntry>, String>,
        cx: &mut Context<Self>,
    ) {
        match result {
            Ok(entries) => self.project_pane(request, Some(Arc::new(entries)), cx),
            Err(error) => self.directory_failed(request, error),
        }
        cx.notify();
    }

    fn directory_failed(&mut self, request: RequestKey, error: String) {
        let Some(tab) = self.tabs.iter_mut().find(|tab| tab.accepts(request)) else {
            return;
        };
        let pane = tab
            .panes
            .iter_mut()
            .find(|p| p.id == request.pane_id)
            .unwrap();
        pane.loading = if pane.entries.is_empty() {
            LoadState::Failed(error)
        } else {
            LoadState::Partial(error)
        };
    }
    pub fn set_group(&mut self, group: projection::Group, cx: &mut Context<Self>) {
        self.tab_mut().group = group;
        self.sort_menu = false;
        if group != projection::Group::Application {
            self.reproject(cx);
            return;
        }
        let tab = self.tab();
        let pane = tab.pane();
        let request = RequestKey {
            tab_id: tab.id,
            pane_id: pane.id,
            generation: pane.generation,
        };
        let entries = pane.entries.clone();
        cx.spawn(async move |this, cx| {
            let mut names = std::collections::HashMap::new();
            for chunk in entries.chunks(24) {
                let chunk = chunk.to_vec();
                let batch = this
                    .update(cx, |this, _| {
                        if !this.tabs.iter().any(|t| {
                            t.accepts(request) && t.group == projection::Group::Application
                        }) {
                            return None;
                        }
                        Some(
                            chunk
                                .into_iter()
                                .filter(|entry| {
                                    !entry.is_dir && matches!(entry.key.0, Location::Local(_))
                                })
                                .map(|entry| {
                                    let name = aether_platform_macos::workspace::open_with_options(
                                        &entry.path,
                                    )
                                    .ok()
                                    .and_then(|options| {
                                        options.into_iter().find(|app| app.is_default)
                                    })
                                    .map(|app| app.name)
                                    .unwrap_or_else(|| "无默认应用".into());
                                    (entry.key, name)
                                })
                                .collect::<Vec<_>>(),
                        )
                    })
                    .ok()
                    .flatten();
                let Some(batch) = batch else {
                    return;
                };
                names.extend(batch);
                cx.background_executor()
                    .timer(std::time::Duration::from_millis(8))
                    .await;
            }
            let _ = this.update(cx, |this, cx| {
                if let Some(tab) = this
                    .tabs
                    .iter_mut()
                    .find(|t| t.accepts(request) && t.group == projection::Group::Application)
                {
                    let pane = tab
                        .panes
                        .iter_mut()
                        .find(|p| p.id == request.pane_id)
                        .unwrap();
                    pane.projection_metadata.applications = names;
                    this.reproject_key(request, cx);
                }
            });
        })
        .detach();
    }
    pub fn cycle_sort(&mut self, sort: projection::Sort, cx: &mut Context<Self>) {
        let tab = self.tab_mut();
        if tab.sort == sort {
            if tab.descending {
                tab.sort = projection::Sort::Unsorted;
                tab.descending = false;
            } else {
                tab.descending = true;
            }
        } else {
            tab.sort = sort;
            tab.descending = false;
        }
        self.sort_menu = false;
        self.reproject(cx);
    }
    pub fn reproject(&mut self, cx: &mut Context<Self>) {
        let tab = self.tab();
        let pane = tab.pane();
        self.reproject_key(
            RequestKey {
                tab_id: tab.id,
                pane_id: pane.id,
                generation: pane.generation,
            },
            cx,
        );
    }
    pub(super) fn reproject_key(&self, key: RequestKey, cx: &mut Context<Self>) {
        self.project_pane(key, None, cx);
    }

    fn project_pane(
        &self,
        key: RequestKey,
        replacement: Option<Arc<Vec<FileEntry>>>,
        cx: &mut Context<Self>,
    ) {
        let Some(tab) = self.tabs.iter().find(|t| t.accepts(key)) else {
            return;
        };
        let pane = tab.panes.iter().find(|p| p.id == key.pane_id).unwrap();
        let replacing = replacement.is_some();
        let entries = replacement.unwrap_or_else(|| pane.entries.clone());
        let input_entries = entries.clone();
        let mut metadata = pane.projection_metadata.clone();
        let category_filter = pane.category_filter;
        metadata.category_filter = category_filter;
        let store = self.services.store.clone();
        let query = tab.query.clone();
        let sort = tab.sort;
        let group = tab.group;
        let descending = tab.descending;
        let query_copy = query.clone();
        self.job(
            move || {
                if group == projection::Group::Tags {
                    metadata.tags = store.tag_assignments().map_err(|e| e.to_string())?;
                }
                let projected = projection::project_entries_with_metadata(
                    &entries, &query, sort, descending, group, &metadata,
                );
                Ok((projected, metadata))
            },
            move |this, result, cx| {
                let Some(tab) = this.tabs.iter_mut().find(|t| t.accepts(key)) else {
                    return;
                };
                if tab.query != query_copy
                    || tab
                        .panes
                        .iter()
                        .find(|pane| pane.id == key.pane_id)
                        .unwrap()
                        .category_filter
                        != category_filter
                    || tab.sort != sort
                    || tab.group != group
                    || tab.descending != descending
                {
                    if replacing {
                        this.project_pane(key, Some(input_entries), cx);
                    }
                    return;
                }
                let pane = tab.panes.iter_mut().find(|p| p.id == key.pane_id).unwrap();
                // A same-generation sort can finish after a replacement directory.
                if !replacing && !Arc::ptr_eq(&pane.entries, &input_entries) {
                    this.reproject_key(key, cx);
                    return;
                }
                match result {
                    Ok((projected, metadata)) => {
                        pane.selection.retain_visible(&projected.keys);
                        pane.entries = input_entries;
                        pane.projected = projected;
                        pane.projection_metadata = metadata;
                        if replacing {
                            pane.loading = LoadState::Ready;
                        }
                        this.apply_result_reveal(key, cx);
                    }
                    Err(error) if replacing => this.directory_failed(key, error),
                    Err(error) => this.error = Some(error),
                }
            },
            cx,
        );
    }
}
