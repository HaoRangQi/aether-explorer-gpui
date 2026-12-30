//! Directory listings and their projections commit as a coherent snapshot.
use super::*;
use crate::state::directory_entries::DirectoryEntries;
use crate::state::directory_projection::{
    ProjectionCompletion, ProjectionRequest, ProjectionSource,
};

impl Explorer {
    #[cfg(all(feature = "visual-test", target_os = "macos"))]
    pub(crate) fn directory_event_for_test(
        &mut self,
        mut event: aether_core::DirectoryEvent,
        cx: &mut Context<Self>,
    ) {
        let entries = if let aether_core::DirectoryEvent::Batch { entries, .. } = &mut event {
            DirectoryEntries::from(std::mem::take(entries))
        } else {
            DirectoryEntries::default()
        };
        self.receive_directory_event(event, entries, cx);
    }
    #[cfg(all(feature = "visual-test", target_os = "macos"))]
    pub(crate) fn request_watcher_refresh_for_test(
        &mut self,
        pane_index: usize,
        cx: &mut Context<Self>,
    ) {
        self.request_watcher_refresh(pane_index, cx);
    }
    pub fn load_active(&mut self, cx: &mut Context<Self>) {
        let index = self.tab().active_pane();
        self.load_pane(index, cx);
    }
    // 只标记用户发起的导航，重新读取（含监听器刷新）会在 Pane::begin 中撤销旧标记。
    pub(super) fn load_visit(&mut self, origin: Option<PathBuf>, cx: &mut Context<Self>) {
        self.load_active(cx);
        let pane = self.tab_mut().pane_mut();
        pane.visit_pending = matches!(pane.location, Location::Local(_))
            .then_some(crate::state::DirectoryVisit { origin });
    }
    pub fn load_pane(&mut self, pane_index: usize, cx: &mut Context<Self>) {
        let expanded = !self.tab().panes[pane_index].tree.roots.is_empty();
        if expanded {
            self.tab_mut().panes[pane_index].tree.options = None;
            self.sync_tree(pane_index, cx);
        }
        self.load_pane_contents(pane_index, expanded, cx);
    }
    pub(crate) fn load_pane_contents(
        &mut self,
        pane_index: usize,
        preserve: bool,
        cx: &mut Context<Self>,
    ) {
        if self.tab().active_pane() == pane_index {
            self.preview_sizes.clear();
        }
        if self.tab().panes[pane_index].category_scope.is_some() {
            if preserve && !matches!(self.tab().panes[pane_index].loading, LoadState::Loading) {
                let tab = self.tab();
                let pane = &tab.panes[pane_index];
                self.reproject_key(
                    RequestKey {
                        tab_id: tab.id,
                        pane_id: pane.id,
                        generation: pane.generation,
                    },
                    cx,
                );
                return;
            }
            self.load_category_scope(pane_index, cx);
            return;
        }
        let tab = self.tab_mut();
        let tab_id = tab.id;
        let pane = &mut tab.panes[pane_index];
        let request = pane.begin(tab_id);
        pane.access_denied = false;
        let location = pane.location.clone();
        let cancel = pane.cancel.clone();
        let reveal_hidden = pane.reveal_hidden;
        // 集合也持有本地对象。刷新时保留旧快照，提交前才能判断同路径的对象是否已被替换。
        if preserve || matches!(location, Location::Collection(_)) && !pane.entries.is_empty() {
            pane.pending_anchor = pane.scroll_anchor();
        } else {
            pane.entries = Arc::default();
            pane.set_projection(Default::default());
        }
        let hidden = self.settings.bool("showHiddenFiles") || reveal_hidden;
        let store = self.services.store.clone();
        let remote_service = self.services.remote.clone();
        let semaphore = self.services.directory_slots.clone();
        let services = self.services.clone();
        if let Location::Local(path) = &location {
            #[cfg(all(feature = "visual-test", target_os = "macos"))]
            crate::ui_test::responsiveness::bind(request, path);
            self.ensure_watcher(pane_index, path.clone(), cx);
            if !preserve {
                self.load_local_stream(path.clone(), hidden, request, cancel, cx);
                return;
            }
        }
        let task = services.runtime.spawn(async move {
            let _permit = semaphore
                .acquire_owned()
                .await
                .map_err(|error| aether_core::AppError::internal(error.to_string()))?;
            tokio::task::spawn_blocking(move || {
                crate::services::directory::read_snapshot(
                    &location,
                    hidden,
                    &cancel,
                    &store,
                    &remote_service,
                )
            })
            .await
            .map_err(|error| aether_core::AppError::internal(error.to_string()))?
        });
        cx.spawn(async move |this, cx| {
            let result = task
                .await
                .map_err(|error| aether_core::AppError::internal(error.to_string()))
                .and_then(|result| result);
            let _ = this.update(cx, |this, cx| {
                let result = result.map(|snapshot| {
                    if !preserve
                        && let Some((id, revision)) = snapshot.remote_root
                        && this.tabs.iter().any(|tab| tab.accepts(request))
                    {
                        this.remember_remote_open(id, revision, cx);
                    }
                    snapshot.entries
                });
                this.receive_directory(request, result, cx);
            });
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
            if cancel.is_cancelled() {
                return;
            }
            let subscription = match watcher.subscribe(&path) {
                Ok(subscription) => subscription,
                Err(error) => {
                    let _ = sender.blocking_send(Some(error));
                    return;
                }
            };
            while !cancel.is_cancelled() {
                match subscription
                    .receiver
                    .recv_timeout(std::time::Duration::from_millis(250))
                {
                    Ok(event) if event.detail.is_none() => {
                        // 普通刷新可合并；终止消息必须排在刷新后送达，不能因队满丢失。
                        if let Err(tokio::sync::mpsc::error::TrySendError::Closed(_)) =
                            sender.try_send(None)
                        {
                            return;
                        }
                    }
                    Ok(event) => {
                        let _ =
                            sender.blocking_send(event.detail.map(aether_core::AppError::internal));
                        return;
                    }
                    Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
                    Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
                        let _ = sender.blocking_send(Some(aether_core::AppError::internal(
                            "Directory watch ended",
                        )));
                        return;
                    }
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
                            this.tabs[tab_index].panes[pane_index].stop_watching();
                            // 路径消失或无权访问已有窗格内的重试/授权提示，不再重复弹全窗错误。
                            if tab_index == this.active_tab
                                && !matches!(
                                    error.kind,
                                    aether_core::AppErrorKind::NotFound
                                        | aether_core::AppErrorKind::PermissionDenied
                                )
                            {
                                this.error = Some(crate::i18n::app_error(&error));
                            }
                            cx.notify();
                            return false;
                        }
                        if this.active_tab == tab_index {
                            this.request_watcher_refresh(pane_index, cx);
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
    fn request_watcher_refresh(&mut self, pane_index: usize, cx: &mut Context<Self>) {
        if self.tab_mut().panes[pane_index].defer_watcher_refresh() {
            return;
        }
        self.load_pane_contents(pane_index, true, cx);
    }
    fn complete_directory_read(&mut self, request: RequestKey, cx: &mut Context<Self>) {
        let Some(tab_index) = self.tabs.iter().position(|tab| tab.accepts(request)) else {
            return;
        };
        let Some(pane_index) = self.tabs[tab_index]
            .panes
            .iter()
            .position(|pane| pane.id == request.pane_id)
        else {
            return;
        };
        let follow_up = self.tabs[tab_index].panes[pane_index].finish_directory_read();
        if follow_up && tab_index == self.active_tab {
            self.load_pane_contents(pane_index, true, cx);
        }
    }
    pub fn activate_tab(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        if index >= self.tabs.len() {
            return;
        }
        crate::state::tab_transfer::suspend(self.tab_mut());
        self.typeahead.clear();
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
                    #[cfg(all(feature = "visual-test", target_os = "macos"))]
                    if matches!(event, aether_core::DirectoryEvent::Finished { .. }) {
                        crate::ui_test::responsiveness::scan_finished(request);
                    }
                    sender.blocking_send(event).is_ok()
                })
            })
            .await;
        });
        cx.spawn(async move |this, cx| {
            while let Some(event) = receiver.recv().await {
                for mut event in crate::state::directory_delivery::split_event(event) {
                    let is_batch = matches!(event, aether_core::DirectoryEvent::Batch { .. });
                    let batch =
                        if let aether_core::DirectoryEvent::Batch { entries, .. } = &mut event {
                            let entries = std::mem::take(entries);
                            cx.background_executor()
                                .spawn(async move { DirectoryEntries::from(entries) })
                                .await
                        } else {
                            DirectoryEntries::default()
                        };
                    if this
                        .update(cx, |this, cx| {
                            this.receive_directory_event(event, batch, cx)
                        })
                        .ok()
                        != Some(true)
                    {
                        return;
                    }
                    if is_batch {
                        // 把下一片重新排入 GPUI 前台队列，让已就绪的输入和帧先运行。
                        tokio::task::yield_now().await;
                    }
                }
            }
        })
        .detach();
    }
    fn receive_directory_event(
        &mut self,
        event: aether_core::DirectoryEvent,
        batch: DirectoryEntries,
        cx: &mut Context<Self>,
    ) -> bool {
        use aether_core::DirectoryEvent;
        #[cfg(all(feature = "visual-test", target_os = "macos"))]
        let delivery_started = std::time::Instant::now();
        #[cfg(all(feature = "visual-test", target_os = "macos"))]
        let mut delivered_entries = 0;
        let request = match &event {
            DirectoryEvent::Batch { request, .. }
            | DirectoryEvent::Finished { request, .. }
            | DirectoryEvent::Failed { request, .. } => *request,
        };
        let Some(tab_index) = self.tabs.iter().position(|tab| tab.accepts(request)) else {
            return false;
        };
        let Some(pane_index) = self.tabs[tab_index]
            .panes
            .iter()
            .position(|pane| pane.id == request.pane_id)
        else {
            return false;
        };
        let tab = &mut self.tabs[tab_index];
        let query = tab.browser_for(pane_index).query.to_lowercase();
        let pane = &mut tab.panes[pane_index];
        let read_finished = match event {
            DirectoryEvent::Batch { .. } => {
                #[cfg(all(feature = "visual-test", target_os = "macos"))]
                {
                    delivered_entries = batch.len();
                }
                let start = pane.entries.len();
                #[cfg(all(feature = "visual-test", target_os = "macos"))]
                if Arc::strong_count(&pane.entries) > 1 {
                    crate::ui_test::responsiveness::shared_append(request, start);
                }
                Arc::make_mut(&mut pane.entries).append_prepared(batch);
                for index in start..pane.entries.len() {
                    let entry = &pane.entries[index];
                    let kind = crate::state::categories::classify(entry);
                    pane.projected.category_counts.add_kind(kind);
                    if (query.is_empty() || entry.display_name.to_lowercase().contains(&query))
                        && pane
                            .category_filter
                            .is_none_or(|filter| filter.matches_kind(kind))
                    {
                        pane.projected.has_media |= matches!(
                            kind,
                            crate::state::categories::Kind::Images
                                | crate::state::categories::Kind::Video
                        );
                        pane.projected
                            .alternating_rows
                            .push(pane.projected.indices.len() % 2 == 1);
                        pane.projected.rows.push(projection::Row::Entry(index));
                        pane.projected.indices.push(index);
                        pane.projected.keys.push(entry.key.clone());
                    }
                }
                false
            }
            DirectoryEvent::Finished { warnings, .. } => {
                pane.loading = if warnings.is_empty() {
                    LoadState::Ready
                } else {
                    LoadState::Partial(
                        warnings
                            .iter()
                            .map(crate::i18n::app_error)
                            .collect::<Vec<_>>()
                            .join("；"),
                    )
                };
                if let Some(visit) = pane.visit_pending.take() {
                    let location = pane.location.clone();
                    self.remember_visit(location, visit.origin, cx);
                }
                true
            }
            DirectoryEvent::Failed { error, .. } => {
                pane.stop_watching();
                pane.visit_pending = None;
                pane.access_denied = error.kind == aether_core::AppErrorKind::PermissionDenied;
                pane.loading = if pane.entries.is_empty() {
                    LoadState::Failed(crate::i18n::app_error(&error))
                } else {
                    LoadState::Partial(crate::i18n::app_error(&error))
                };
                true
            }
        };
        if read_finished {
            self.request_projection(request, ProjectionSource::StreamEnd, cx);
        }
        cx.notify();
        #[cfg(all(feature = "visual-test", target_os = "macos"))]
        crate::ui_test::responsiveness::record_directory_event(
            request,
            delivered_entries,
            read_finished,
            delivery_started.elapsed().as_secs_f64() * 1000.0,
        );
        true
    }
    pub(crate) fn receive_directory(
        &mut self,
        request: RequestKey,
        result: aether_core::Result<DirectoryEntries>,
        cx: &mut Context<Self>,
    ) {
        match result {
            Ok(entries) => self.request_projection(
                request,
                ProjectionSource::Replacement(Arc::new(entries)),
                cx,
            ),
            Err(error) => {
                if let Some(pane) = self
                    .tabs
                    .iter_mut()
                    .find(|tab| tab.accepts(request))
                    .and_then(|tab| tab.panes.iter_mut().find(|pane| pane.id == request.pane_id))
                {
                    pane.stop_watching();
                    pane.access_denied = error.kind == aether_core::AppErrorKind::PermissionDenied;
                }
                self.directory_failed(request, crate::i18n::app_error(&error));
                self.complete_directory_read(request, cx);
            }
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
    pub(crate) fn reconcile_file_views(&mut self, cx: &mut Context<Self>) {
        // 只重算受影响的浏览侧，不重读磁盘或断开另一侧的监听。挂起标签在恢复时重新取快照。
        let mut keys = Vec::new();
        for (i, tab) in self.tabs.iter_mut().enumerate() {
            for index in 0..tab.browsers.len() {
                if tab.browsers[index]
                    .file_view
                    .as_ref()
                    .is_some_and(|key| self.plugin_workbench.file_view(key).is_none())
                {
                    tab.browsers[index].file_view = None;
                    if i == self.active_tab {
                        keys.extend(tab.projection_keys(index));
                    }
                }
            }
        }
        for key in keys {
            self.reproject_key(key, cx);
        }
    }

    pub(crate) fn set_file_view(
        &mut self,
        view: crate::state::file_view::ViewRef,
        cx: &mut Context<Self>,
    ) {
        self.sort_menu = false;
        if self.plugin_workbench.file_view(&view).is_some()
            && self.tab().pane().category_scope.is_none()
        {
            self.tab_mut()
                .choose_group(projection::Group::None, Some(view));
            self.reproject(cx);
        }
    }

    pub fn set_group(&mut self, group: projection::Group, cx: &mut Context<Self>) {
        self.tab_mut().choose_group(group, None);
        self.sort_menu = false;
        for key in self.tab().projection_keys(self.tab().active_browser) {
            if group == projection::Group::Application {
                self.load_application_group(key, cx);
            } else {
                self.reproject_key(key, cx);
            }
        }
    }

    fn load_application_group(&self, request: RequestKey, cx: &mut Context<Self>) {
        let Some(pane) = self.tab().panes.iter().find(|p| p.id == request.pane_id) else {
            return;
        };
        let entries = pane.entries.clone();
        cx.spawn(async move |this, cx| {
            let mut names = std::collections::HashMap::new();
            let mut entries = entries.iter();
            loop {
                let chunk = entries.by_ref().take(24).cloned().collect::<Vec<_>>();
                if chunk.is_empty() {
                    break;
                }
                let batch = this
                    .update(cx, |this, _| {
                        if !this.tabs.iter().any(|t| {
                            t.accepts(request)
                                && t.panes
                                    .iter()
                                    .position(|p| p.id == request.pane_id)
                                    .is_some_and(|index| {
                                        t.browser_for(index).group == projection::Group::Application
                                    })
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
                                    let name =
                                        aether_platform::workspace::open_with_options(&entry.path)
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
                if let Some(tab) = this.tabs.iter_mut().find(|t| {
                    t.accepts(request)
                        && t.panes
                            .iter()
                            .position(|p| p.id == request.pane_id)
                            .is_some_and(|index| {
                                t.browser_for(index).group == projection::Group::Application
                            })
                }) {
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
        let tab = self.tab_mut().browser_mut();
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
        for key in self.tab().projection_keys(self.tab().active_browser) {
            self.reproject_key(key, cx);
        }
    }
    pub(super) fn reproject_key(&mut self, key: RequestKey, cx: &mut Context<Self>) {
        self.request_projection(key, ProjectionSource::ViewChange, cx);
    }

    pub(super) fn request_projection(
        &mut self,
        key: RequestKey,
        source: ProjectionSource,
        cx: &mut Context<Self>,
    ) {
        let Some(tab) = self.tabs.iter_mut().find(|tab| tab.accepts(key)) else {
            return;
        };
        let index = tab
            .panes
            .iter()
            .position(|pane| pane.id == key.pane_id)
            .unwrap();
        // 大小补全不改变条目索引。保持当前顺序，避免每批都重排整表并滚走眼前的行。
        // 按大小排序、分组或已有投影在途时仍需合并请求，确保用户选择的条件生效。
        if let ProjectionSource::Enrichment(entries) = &source
            && tab.browser_for(index).group != projection::Group::Size
            && tab.browser_for(index).sort != projection::Sort::Size
            && tab.panes[index].projection_queue.is_idle()
        {
            tab.panes[index].entries = entries.clone();
            cx.notify();
            return;
        }
        let query = tab.browser_for(index).query.clone();
        if let Some(request) = tab.panes[index].projection_queue.request(source, &query) {
            self.project_pane(key, request, cx);
        }
    }

    fn project_pane(&self, key: RequestKey, request: ProjectionRequest, cx: &mut Context<Self>) {
        let Some(tab) = self.tabs.iter().find(|t| t.accepts(key)) else {
            return;
        };
        let index = tab.panes.iter().position(|p| p.id == key.pane_id).unwrap();
        let pane = &tab.panes[index];
        let browser = tab.browser_for(index);
        let finishes_read = matches!(
            request.source,
            ProjectionSource::StreamEnd | ProjectionSource::Replacement(_)
        );
        let replacing = matches!(
            request.source,
            ProjectionSource::Replacement(_) | ProjectionSource::Enrichment(_)
        );
        let entries = match &request.source {
            ProjectionSource::Replacement(entries) | ProjectionSource::Enrichment(entries) => {
                entries.clone()
            }
            _ => pane.entries.clone(),
        };
        let input_entries = entries.clone();
        let mut metadata = pane.projection_metadata.clone();
        let category_filter = pane.category_filter;
        metadata.category_filter = category_filter;
        metadata.directory_groups = pane.category_scope.is_some();
        let file_view = tab.view_for(index).cloned();
        metadata.file_view = file_view
            .as_ref()
            .and_then(|key| self.plugin_workbench.file_view(key));
        let store = self.services.store.clone();
        let query = browser.query.clone();
        let sort = browser.sort;
        let group = browser.group;
        let descending = browser.descending;
        let query_copy = query.clone();
        self.job(
            move || {
                if group == projection::Group::Tags || sort == projection::Sort::Tags {
                    metadata.tags = store
                        .tag_assignments()
                        .map_err(crate::i18n::UiError::from)?;
                }
                let projected = projection::project_directory_entries(
                    &entries, &query, sort, descending, group, &metadata,
                );
                metadata.file_view = None;
                Ok((projected, metadata))
            },
            move |this, result, cx| {
                let active = this.tab().id == key.tab_id && this.tab().pane().id == key.pane_id;
                let Some(tab) = this.tabs.iter_mut().find(|t| t.accepts(key)) else {
                    return;
                };
                let index = tab.panes.iter().position(|p| p.id == key.pane_id).unwrap();
                let browser = tab.browser_for(index);
                let current_query = browser.query.clone();
                let matches_options = current_query == query_copy
                    && tab.view_for(index) == file_view.as_ref()
                    && browser.sort == sort
                    && browser.group == group
                    && browser.descending == descending;
                let enabled = tab.tree_enabled(index);
                let pane = &mut tab.panes[index];
                let matches_view = matches_options && pane.category_filter == category_filter;
                let current =
                    matches_view && (replacing || Arc::ptr_eq(&pane.entries, &input_entries));
                // 普通查询仍由原有 debounce 请求；读取终态和同条件的新快照只续接一项。
                let retry = !current && (finishes_read || matches_view);
                match pane
                    .projection_queue
                    .complete(request, retry, &current_query)
                {
                    ProjectionCompletion::Next(next) => {
                        this.project_pane(key, next, cx);
                        return;
                    }
                    ProjectionCompletion::Obsolete => return,
                    ProjectionCompletion::Finished => {}
                }
                if !current {
                    return;
                }
                match result {
                    Ok((projected, metadata)) => {
                        if !enabled {
                            pane.tree = Default::default();
                        }
                        if !pane.tree.roots.is_empty() {
                            this.pointer.marquee = None;
                            if pane.pending_anchor.is_none() {
                                pane.pending_anchor = pane.scroll_anchor();
                            }
                        }
                        if replacing && finishes_read && pane.selection_replaced(&input_entries) {
                            pane.selection.clear();
                            if active {
                                this.preview_generation += 1;
                                this.preview_attachment = None;
                                this.native_preview = None;
                                this.preview_text = None;
                                this.preview_sizes.clear();
                            }
                        }
                        pane.selection.retain_visible(&projected.keys);
                        pane.entries = input_entries;
                        pane.set_projection(projected);
                        pane.projection_metadata = metadata;
                        if finishes_read || !pane.tree.roots.is_empty() {
                            pane.restore_scroll_anchor();
                        }
                        #[cfg(all(feature = "visual-test", target_os = "macos"))]
                        if finishes_read {
                            crate::ui_test::responsiveness::committed(
                                key,
                                pane.projected.indices.len(),
                            );
                        }
                        if replacing && finishes_read {
                            pane.loading = LoadState::Ready;
                        }
                        this.apply_result_reveal(key, cx);
                    }
                    Err(error) if replacing && finishes_read => this.directory_failed(key, error),
                    Err(error) => this.error = Some(error),
                }
                // 尾刷可保留刚提交的成对快照。提前换代会使持续失效的目录一直丢弃排序结果。
                if finishes_read {
                    this.complete_directory_read(key, cx);
                }
            },
            cx,
        );
    }
}
