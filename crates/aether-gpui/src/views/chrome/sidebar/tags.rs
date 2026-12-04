//! Store-backed tag commands shared by the sidebar and file action menus.
use super::{SidebarState, model};
use crate::app::Explorer;
use aether_core::Location;
use gpui_kit::*;
use std::collections::HashMap;

struct TagSnapshot {
    tags: Vec<String>,
    assignments: HashMap<Location, Vec<String>>,
    favorites: std::collections::HashSet<Location>,
}

impl SidebarState {
    fn receive_tags(&mut self, snapshot: TagSnapshot) {
        self.tags = snapshot.tags;
        self.assignments = snapshot.assignments;
        self.favorites = snapshot.favorites;
    }
}

impl Explorer {
    /// Refresh a UI projection; all reads run on the existing blocking worker.
    pub fn refresh_sidebar_tags(&mut self, cx: &mut Context<Self>) {
        self.sidebar.tags_generation += 1;
        let generation = self.sidebar.tags_generation;
        self.sidebar.tags_loading = true;
        self.sidebar.tags_error = None;
        let store = self.services.store.clone();
        self.job(
            move || {
                Ok(TagSnapshot {
                    tags: store.all_tags().map_err(crate::i18n::UiError::from)?,
                    assignments: store
                        .tag_assignments()
                        .map_err(crate::i18n::UiError::from)?,
                    favorites: store
                        .favorites()
                        .map_err(crate::i18n::UiError::from)?
                        .into_iter()
                        .collect(),
                })
            },
            move |this, result, _| {
                if this.sidebar.tags_generation != generation {
                    return;
                }
                this.sidebar.tags_loading = false;
                match result {
                    Ok(snapshot) => this.sidebar.receive_tags(snapshot),
                    Err(error) => this.sidebar.tags_error = Some(error),
                }
            },
            cx,
        );
    }

    /// Checkbox semantics match the original multi-selection tag menu.
    /// This is only a cached presentation; writes always re-read the Store.
    pub fn selected_tag_checked(&self, tag: &str) -> bool {
        let selected = self.selected();
        let assignments = selected
            .iter()
            .map(|entry| {
                self.sidebar
                    .assignments
                    .get(&entry.key.0)
                    .map(Vec::as_slice)
                    .unwrap_or_default()
            })
            .collect::<Vec<_>>();
        model::all_have_tag(&assignments, tag)
    }

    pub fn tags_updating(&self) -> bool {
        self.sidebar.tags_updating
    }

    /// Remove only when every selected item has the tag; otherwise add to all.
    /// The selected locations are captured before work is queued, and unrelated
    /// custom/color tags are retained. The menu can disable while this is busy.
    pub fn toggle_selected_tag(&mut self, tag: &str, cx: &mut Context<Self>) {
        if self.sidebar.tags_updating {
            return;
        }
        let locations = self
            .selected()
            .into_iter()
            .map(|entry| entry.key.0)
            .collect::<Vec<_>>();
        if locations.is_empty() {
            return;
        }
        self.sidebar.tags_updating = true;
        let tag = tag.to_owned();
        let store = self.services.store.clone();
        self.job(
            move || {
                let before = locations
                    .iter()
                    .map(|location| store.tags_for(location).map_err(crate::i18n::UiError::from))
                    .collect::<Result<Vec<_>, _>>()?;
                let updates = locations
                    .into_iter()
                    .zip(model::toggled_tag_values(&before, &tag))
                    .collect::<Vec<_>>();
                for (index, (location, tags)) in updates.iter().enumerate() {
                    store.assign_tags(location, tags).map_err(|error| {
                        crate::i18n::UiError::Partial {
                            completed: index,
                            total: updates.len(),
                            error,
                        }
                    })?;
                }
                Ok(updates)
            },
            |this, result, cx| {
                this.sidebar.tags_updating = false;
                match result {
                    Ok(updates) => {
                        this.show_notice(
                            format!(
                                "{} {}",
                                this.t("标签已更新：", "Tags updated:"),
                                updates.len()
                            ),
                            cx,
                        );
                        for (location, tags) in updates {
                            this.sidebar.assignments.insert(location, tags);
                        }
                    }
                    Err(error) => this.error = Some(error),
                }
                // A partial batch is explicit in the error, and both projections
                // refresh even then so the UI reflects acknowledged Store writes.
                this.refresh_sidebar_tags(cx);
                this.load_active(cx);
            },
            cx,
        );
        cx.notify();
    }
}
