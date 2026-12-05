//! 粗算在目录交付后串行运行；详情精算拥有独立且可取消的选区请求。
use super::*;
use crate::state::{
    directory_projection::ProjectionSource,
    directory_sizes::{PreviewSizeKey, is_local_directory},
};
use aether_core::{OperationContext, fs::SizeBudget};
use std::time::{Duration, Instant};

impl Explorer {
    pub(super) fn start_directory_size_estimates(
        &mut self,
        key: RequestKey,
        cx: &mut Context<Self>,
    ) {
        let Some(pane) = self
            .tabs
            .iter_mut()
            .find(|tab| tab.accepts(key))
            .and_then(|tab| tab.panes.iter_mut().find(|pane| pane.id == key.pane_id))
        else {
            return;
        };
        if pane.size_scan_started {
            return;
        }
        pane.size_scan_started = true;
        let entries = pane.entries.clone();
        let cancel = pane.cancel.clone();
        let slots = self.services.quick_size_slots.clone();
        let (sender, mut receiver) = tokio::sync::mpsc::channel(1);
        self.services.runtime.spawn(async move {
            let Ok(_permit) = slots.acquire_owned().await else {
                return;
            };
            if cancel.is_cancelled() {
                return;
            }
            let _ = tokio::task::spawn_blocking(move || {
                let context = OperationContext::new(cancel);
                let mut snapshot = entries.as_ref().clone();
                let mut changed = 0;
                let mut last = Instant::now();
                for index in 0..snapshot.len() {
                    if context.cancel.is_cancelled() {
                        return;
                    }
                    let entry = &snapshot[index];
                    if !is_local_directory(entry) {
                        continue;
                    }
                    let Ok(size) = aether_core::fs::directory_size(
                        &entry.path,
                        Some(SizeBudget::default()),
                        &context,
                    ) else {
                        continue;
                    };
                    let entry = snapshot.get_mut(index).unwrap();
                    entry.size_bytes = Some(size.bytes);
                    entry.allocated_bytes = Some(size.allocated_bytes);
                    entry.size_is_approximate = size.is_approximate;
                    changed += 1;
                    if changed >= 8 || last.elapsed() >= Duration::from_millis(80) {
                        if sender.blocking_send(Arc::new(snapshot.clone())).is_err() {
                            return;
                        }
                        changed = 0;
                        last = Instant::now();
                    }
                }
                if changed > 0 && !context.cancel.is_cancelled() {
                    let _ = sender.blocking_send(Arc::new(snapshot));
                }
            })
            .await;
        });
        cx.spawn(async move |this, cx| {
            while let Some(entries) = receiver.recv().await {
                let accepted = this
                    .update(cx, |this, cx| {
                        if !this.tabs.iter().any(|tab| tab.accepts(key)) {
                            return false;
                        }
                        this.request_projection(key, ProjectionSource::Enrichment(entries), cx);
                        true
                    })
                    .unwrap_or(false);
                if !accepted {
                    return;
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
                    && pane.selection.selected.len() == key.entries.len()
                    && key
                        .entries
                        .iter()
                        .all(|key| pane.selection.selected.contains(key))
                {
                    this.preview_sizes.finish(request.id, result);
                }
            },
            cx,
        );
    }
}
