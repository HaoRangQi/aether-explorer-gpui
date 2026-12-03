use super::*;
use crate::state::{
    categories::scan::{self, Event},
    directory_projection::ProjectionSource,
};

impl Explorer {
    pub(crate) fn load_category_scope(&mut self, index: usize, cx: &mut Context<Self>) {
        let tab_id = self.tab().id;
        let pane = &mut self.tab_mut().panes[index];
        let request = pane.begin(tab_id);
        let filter = pane.category_filter.expect("category scope has a type");
        let scope = pane.category_scope.as_mut().expect("category scope");
        scope.stats = Default::default();
        scope.stopped = false;
        let root = scope.root.clone();
        pane.watcher_cancel.cancel();
        pane.watching = false;
        pane.entries = Arc::default();
        pane.set_projection(Default::default());
        let cancel = pane.cancel.clone();
        let hidden = self.settings.bool("showHiddenFiles");
        let semaphore = self.services.directory_slots.clone();
        let (sender, mut receiver) = tokio::sync::mpsc::channel(4);
        self.services.runtime.spawn(async move {
            let Ok(_permit) = semaphore.acquire_owned().await else {
                return;
            };
            let _ = tokio::task::spawn_blocking(move || {
                scan::scan(&root, filter, hidden, &cancel, |event| {
                    sender.blocking_send(event).is_ok()
                })
            })
            .await;
        });
        cx.spawn(async move |this, cx| {
            while let Some(event) = receiver.recv().await {
                if this
                    .update(cx, |this, cx| {
                        let Some(tab) = this.tabs.iter_mut().find(|tab| tab.accepts(request))
                        else {
                            return false;
                        };
                        let pane = tab
                            .panes
                            .iter_mut()
                            .find(|pane| pane.id == request.pane_id)
                            .unwrap();
                        let Some(scope) = pane.category_scope.as_mut() else {
                            return false;
                        };
                        let finished = matches!(event, Event::Finished(_));
                        let changed = matches!(event, Event::Batch(..));
                        scope.stats = match event {
                            Event::Batch(entries, stats) => {
                                Arc::make_mut(&mut pane.entries).extend(entries);
                                stats
                            }
                            Event::Progress(stats) | Event::Finished(stats) => stats,
                        };
                        if finished {
                            pane.loading = if scope.stats.inaccessible == 0 {
                                LoadState::Ready
                            } else {
                                LoadState::Partial(crate::i18n::text(
                                    &format!("{} 个位置无法读取", scope.stats.inaccessible),
                                    &format!(
                                        "{} locations could not be read",
                                        scope.stats.inaccessible
                                    ),
                                ))
                            };
                        }
                        if finished {
                            this.request_projection(request, ProjectionSource::StreamEnd, cx);
                        } else if changed {
                            this.reproject_key(request, cx);
                        }
                        cx.notify();
                        true
                    })
                    .ok()
                    != Some(true)
                {
                    break;
                }
                tokio::task::yield_now().await;
            }
        })
        .detach();
        cx.notify();
    }

    pub(crate) fn stop_category_scan(&mut self, cx: &mut Context<Self>) {
        let pane = self.tab_mut().pane_mut();
        if let Some(scope) = pane.category_scope.as_mut() {
            scope.stopped = true;
            pane.cancel.cancel();
        }
        cx.notify();
    }
}
