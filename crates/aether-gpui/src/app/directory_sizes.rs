//! 粗算在目录交付后串行运行；详情精算拥有独立且可取消的选区请求。
use super::*;
use crate::state::{
    directory_projection::ProjectionSource,
    directory_sizes::{PreviewSizeKey, is_local_directory},
};
use aether_core::{OperationContext, fs::SizeBudget};

impl Explorer {
    pub(super) fn sync_directory_estimates(&mut self, cx: &mut Context<Self>) {
        if self.settings.bool("showFolderSizeInList") {
            return;
        }
        let mut changed = Vec::new();
        for tab in &mut self.tabs {
            for pane in &mut tab.panes {
                if pane.clear_estimates() {
                    changed.push(RequestKey {
                        tab_id: tab.id,
                        pane_id: pane.id,
                        generation: pane.generation,
                    });
                }
            }
        }
        for key in changed {
            self.reproject_key(key, cx);
        }
    }

    pub(crate) fn estimate_visible_folder(
        &mut self,
        pane_index: usize,
        index: usize,
        cx: &mut Context<Self>,
    ) {
        // 首帧偏好加载完毕之前不启动任何粗算。
        if !self.settings_loaded || !self.settings.bool("showFolderSizeInList") {
            return;
        }
        let tab = self.tab_mut();
        let pane = &mut tab.panes[pane_index];
        let Some((mut requests, cancel)) = pane.request_estimate(index) else {
            return;
        };
        let key = RequestKey {
            tab_id: tab.id,
            pane_id: pane.id,
            generation: pane.generation,
        };
        let mut entries = pane.entries.clone();
        let slots = self.services.quick_size_slots.clone();
        let runtime = self.services.runtime.handle().clone();
        cx.spawn(async move |this, cx| {
            loop {
                let mut indices = Vec::with_capacity(8);
                if requests.recv_many(&mut indices, 8).await == 0 || cancel.is_cancelled() {
                    break;
                }
                // 仅在实际统计时持有串行槽位，空闲的窗格不会阻塞另一侧。
                let permit = tokio::select! {
                    _ = cancel.cancelled() => break,
                    permit = slots.clone().acquire_owned() => match permit {
                        Ok(permit) => permit,
                        Err(_) => break,
                    }
                };
                let context = OperationContext::new(cancel.clone());
                let Ok(snapshot) = runtime
                    .spawn_blocking(move || {
                        let _permit = permit;
                        for index in indices {
                            if context.cancel.is_cancelled() {
                                break;
                            }
                            let Ok(size) = aether_core::fs::directory_size(
                                &entries[index].path,
                                Some(SizeBudget::default()),
                                &context,
                            ) else {
                                continue;
                            };
                            let entry = Arc::make_mut(&mut entries).get_mut(index).unwrap();
                            entry.size_bytes = Some(size.bytes);
                            entry.allocated_bytes = Some(size.allocated_bytes);
                            entry.size_is_approximate = size.is_approximate;
                        }
                        entries
                    })
                    .await
                else {
                    break;
                };
                if cancel.is_cancelled() {
                    break;
                }
                entries = snapshot.clone();
                if this
                    .update(cx, |this, cx| {
                        this.request_projection(key, ProjectionSource::Enrichment(snapshot), cx);
                    })
                    .is_err()
                {
                    break;
                }
            }
        })
        .detach();
    }

    pub(crate) fn sync_preview_sizes(&mut self, entries: &[FileEntry], cx: &mut Context<Self>) {
        if !entries.iter().any(is_local_directory)
            || entries
                .iter()
                .any(|entry| !matches!(entry.key.0, Location::Local(_)))
        {
            self.preview_sizes.clear();
            return;
        }
        let tab = self.tab();
        let pane = tab.pane();
        let key = PreviewSizeKey {
            directory: RequestKey {
                tab_id: tab.id,
                pane_id: pane.id,
                generation: pane.generation,
            },
            entries: entries.iter().map(|entry| entry.key.clone()).collect(),
        };
        let Some(request) = self.preview_sizes.start(key.clone()) else {
            return;
        };
        let paths = entries
            .iter()
            .map(|entry| entry.path.clone())
            .collect::<Vec<_>>();
        let context = OperationContext::new(request.cancel);
        self.job(
            move || {
                #[cfg(all(feature = "visual-test", target_os = "macos"))]
                crate::ui_test::wait_for_preview_size_scan(&context.cancel);
                aether_core::fs::selection_size(&paths, &context)
                    .map_err(crate::i18n::UiError::from)
            },
            move |this, result, _| {
                let tab = this.tab();
                let pane = tab.pane();
                if this.show_preview
                    && this.page == Page::Files
                    && tab.accepts(key.directory)
                    && pane.id == key.directory.pane_id
                    && pane.selection.targets().len() == key.entries.len()
                    && key
                        .entries
                        .iter()
                        .all(|key| pane.selection.targets().contains(key))
                {
                    this.preview_sizes.finish(request.id, result);
                }
            },
            cx,
        );
    }
}
