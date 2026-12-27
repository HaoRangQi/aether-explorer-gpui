//! Stable identities define transfer and activation; vector positions are only insertion boundaries.
use super::Tab;

pub(crate) struct TabBatch {
    pub tabs: Vec<Tab>,
    pub active_id: u64,
}

pub(crate) fn reorder(tabs: &mut Vec<Tab>, active: &mut usize, id: u64, boundary: usize) {
    let Some(old) = tabs.iter().position(|tab| tab.id == id) else {
        return;
    };
    let active_id = tabs[*active].id;
    let boundary = boundary.min(tabs.len());
    let index = boundary.saturating_sub(usize::from(old < boundary));
    let tab = tabs.remove(old);
    tabs.insert(index, tab);
    *active = tabs.iter().position(|tab| tab.id == active_id).unwrap();
}

pub(crate) fn take(tabs: &mut Vec<Tab>, active: &mut usize, ids: &[u64]) -> Option<TabBatch> {
    let wanted: std::collections::HashSet<_> = ids.iter().copied().collect();
    if wanted.is_empty()
        || wanted.len() != ids.len()
        || !wanted.iter().all(|id| tabs.iter().any(|tab| tab.id == *id))
    {
        return None;
    }
    let active_id = tabs.get(*active)?.id;
    let neighbor = *active;
    let (moved, remaining): (Vec<_>, Vec<_>) = std::mem::take(tabs)
        .into_iter()
        .partition(|tab| wanted.contains(&tab.id));
    *tabs = remaining;
    *active = tabs
        .iter()
        .position(|tab| tab.id == active_id)
        .unwrap_or_else(|| neighbor.min(tabs.len().saturating_sub(1)));
    let active_id = if wanted.contains(&active_id) {
        active_id
    } else {
        moved[0].id
    };
    Some(TabBatch {
        tabs: moved,
        active_id,
    })
}

pub(crate) fn insert(tabs: &mut Vec<Tab>, active: &mut usize, batch: TabBatch, boundary: usize) {
    let boundary = boundary.min(tabs.len());
    let active_id = batch.active_id;
    tabs.splice(boundary..boundary, batch.tabs);
    *active = tabs.iter().position(|tab| tab.id == active_id).unwrap();
    super::tab_groups::normalize(tabs, active);
}

pub(crate) fn reorder_batch(
    tabs: &mut Vec<Tab>,
    active: &mut usize,
    ids: &[u64],
    boundary: usize,
) -> bool {
    if ids.len() == 1 {
        if !tabs.iter().any(|tab| tab.id == ids[0]) {
            return false;
        }
        reorder(tabs, active, ids[0], boundary);
        super::tab_groups::normalize(tabs, active);
        return true;
    }
    let Some(active_id) = tabs.get(*active).map(|tab| tab.id) else {
        return false;
    };
    let boundary = boundary.min(tabs.len());
    let preceding = tabs
        .iter()
        .take(boundary)
        .filter(|tab| ids.contains(&tab.id))
        .count();
    let Some(batch) = take(tabs, active, ids) else {
        return false;
    };
    insert(tabs, active, batch, boundary - preceding);
    *active = tabs
        .iter()
        .position(|tab| tab.id == active_id)
        .expect("active tab retained");
    true
}

pub(crate) fn suspend(tab: &mut Tab) {
    for browser in &mut tab.browsers {
        let columns_offset = browser.columns_scroll.offset();
        let table_offset = browser.table_scroll.offset();
        browser.columns_scroll = gpui_kit::ScrollHandle::new();
        browser.table_scroll = gpui_kit::ScrollHandle::new();
        browser.columns_scroll.set_offset(columns_offset);
        browser.table_scroll.set_offset(table_offset);
    }
    for pane in &mut tab.panes {
        pane.pending_anchor = pane.scroll_anchor();
        pane.tree = Default::default();
        pane.clear_estimates();
        pane.cancel.cancel();
        pane.watcher_cancel.cancel();
        pane.generation += 1;
        pane.projection_queue.reset();
        pane.watching = false;
        pane.watcher_cancel = aether_core::CancelToken::new();
        pane.scroll = gpui_kit::UniformListScrollHandle::new();
        pane.grouped_grid_scroll =
            gpui_kit::ListState::new(0, gpui_kit::ListAlignment::Top, gpui_kit::px(320.));
        pane.grid_layout = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::ViewMode;
    use aether_core::{CollectionId, Location};

    fn tabs() -> Vec<Tab> {
        (0..3)
            .map(|_| Tab::new(Location::Collection(CollectionId::Favorites)))
            .collect()
    }
    fn ids(tabs: &[Tab]) -> Vec<u64> {
        tabs.iter().map(|t| t.id).collect()
    }

    #[test]
    fn tab_transfer_reorder_keeps_active_identity_and_uses_original_boundary() {
        let mut tabs = tabs();
        let original = ids(&tabs);
        let mut active = 1;
        reorder(&mut tabs, &mut active, original[0], 3);
        assert_eq!(ids(&tabs), vec![original[1], original[2], original[0]]);
        assert_eq!(tabs[active].id, original[1]);
        reorder(&mut tabs, &mut active, original[0], 0);
        assert_eq!(ids(&tabs), original);
        assert_eq!(tabs[active].id, original[1]);
    }
    #[test]
    fn tab_transfer_batch_preserves_order_and_source_active_identity() {
        let mut source = tabs();
        let original = ids(&source);
        let mut active = 1;
        let batch = take(&mut source, &mut active, &[original[2], original[0]]).expect("live IDs");
        assert_eq!(ids(&batch.tabs), vec![original[0], original[2]]);
        assert_eq!(source[active].id, original[1]);
        let mut target = tabs();
        let target_ids = ids(&target);
        let mut target_active = 0;
        insert(&mut target, &mut target_active, batch, 1);
        assert_eq!(
            ids(&target),
            vec![
                target_ids[0],
                original[0],
                original[2],
                target_ids[1],
                target_ids[2]
            ]
        );
        assert_eq!(target[target_active].id, original[0]);
    }
    #[test]
    fn tab_transfer_all_keeps_active_page_and_leaves_no_placeholder() {
        let mut source = tabs();
        let original = ids(&source);
        source[1].browser_mut().query = "preserved".into();
        source[1].set_mode(ViewMode::Columns);
        source[1].expand_column(0, Location::Collection(CollectionId::Recent));
        let mut active = 1;
        let batch = take(&mut source, &mut active, &original).expect("all tabs");
        assert!(source.is_empty());
        let mut target = Vec::new();
        insert(&mut target, &mut active, batch, 0);
        assert_eq!(target[active].id, original[1]);
        assert_eq!(target[active].browser().query, "preserved");
        assert_eq!(target[active].mode(), ViewMode::Columns);
        assert_eq!(target[active].panes.len(), 2);
    }
    #[test]
    fn tab_transfer_missing_or_duplicate_ids_is_atomic_and_duplicate_commit_is_ignored() {
        let mut tabs = tabs();
        let original = ids(&tabs);
        let mut active = 1;
        assert!(take(&mut tabs, &mut active, &[original[0], u64::MAX]).is_none());
        assert!(take(&mut tabs, &mut active, &[original[0], original[0]]).is_none());
        assert!(take(&mut tabs, &mut active, &[]).is_none());
        assert_eq!(ids(&tabs), original);
        assert_eq!(active, 1);
        let batch = take(&mut tabs, &mut active, &[original[1]]).expect("first commit");
        assert_eq!(tabs[active].id, original[2]);
        assert!(take(&mut tabs, &mut active, &[original[1]]).is_none());
        assert_eq!(batch.active_id, original[1]);
    }
}
