use aether_core::{
    ObjectIdentity,
    file_trays::{FileTray, FileTrayItem},
};
use std::{
    collections::{HashMap, HashSet},
    path::PathBuf,
};

#[derive(Default)]
pub(crate) struct FileTraysState {
    pub generation: u64,
    pub trays: Vec<FileTray>,
    pub selected: HashSet<String>,
    pub focused: Option<String>,
    pub list_scroll: gpui_kit::ScrollHandle,
    pub items_scroll: gpui_kit::ScrollHandle,
    pub collecting: Option<Vec<(PathBuf, ObjectIdentity)>>,
    pub collected: bool,
    pub target: Option<PathBuf>,
    pub issues: HashMap<String, String>,
    pub loading: bool,
    pub creating: bool,
    pub renaming: bool,
    pub destructive: Option<bool>,
    initialized: bool,
}

impl FileTraysState {
    pub fn open(
        &mut self,
        sources: Option<Vec<(PathBuf, ObjectIdentity)>>,
        target: Option<PathBuf>,
    ) {
        self.close();
        self.collecting = sources;
        self.target = target;
        self.initialized = false;
        self.selected.clear();
        self.focused = None;
        self.list_scroll.set_offset(Default::default());
        self.items_scroll.set_offset(Default::default());
    }

    pub fn focus_tray(&mut self, id: String) {
        if self.focused.as_ref() != Some(&id) {
            self.items_scroll.set_offset(Default::default());
            self.focused = Some(id);
        }
    }

    pub fn close(&mut self) {
        self.generation = self.generation.wrapping_add(1);
        self.collecting = None;
        self.collected = false;
        self.creating = false;
        self.renaming = false;
        self.destructive = None;
    }

    pub fn accept(&mut self, trays: Vec<FileTray>, issues: HashMap<String, String>) {
        self.selected
            .retain(|id| trays.iter().any(|tray| &tray.id == id));
        if self
            .focused
            .as_ref()
            .is_none_or(|id| !trays.iter().any(|tray| &tray.id == id))
        {
            self.destructive = None;
            self.renaming = false;
            self.items_scroll.set_offset(Default::default());
            self.focused = trays.first().map(|tray| tray.id.clone());
        }
        if !self.initialized {
            self.selected.extend(self.focused.clone());
            self.initialized = true;
        }
        self.trays = trays;
        self.issues = issues;
        self.loading = false;
    }

    pub fn first_collection(&self) -> bool {
        self.collecting.is_some() && self.initialized && self.trays.is_empty()
    }

    pub fn editing(&self) -> bool {
        self.creating || self.renaming || self.destructive.is_some()
    }

    pub fn can_collect(&self) -> bool {
        self.initialized
            && !self.loading
            && !self.editing()
            && self.collecting.is_some()
            && (self.trays.is_empty() || self.focused_tray().is_some())
    }

    pub fn items(&self) -> Vec<FileTrayItem> {
        self.trays
            .iter()
            .filter(|tray| self.selected.contains(&tray.id))
            .flat_map(|tray| tray.items.clone())
            .collect()
    }

    pub fn focused_tray(&self) -> Option<&FileTray> {
        self.trays
            .iter()
            .find(|tray| Some(&tray.id) == self.focused.as_ref())
    }

    pub fn unique_count(&self) -> usize {
        self.items()
            .iter()
            .map(|item| item.location.stable_key())
            .collect::<HashSet<_>>()
            .len()
    }

    pub fn can_transfer(&self) -> bool {
        if self.target.is_none() || self.loading || self.editing() {
            return false;
        }
        let items = self.items();
        !items.is_empty() && items.iter().all(|item| !self.issues.contains_key(&item.id))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tray(id: &str) -> FileTray {
        FileTray {
            id: id.into(),
            name: id.into(),
            items: Vec::new(),
        }
    }

    #[test]
    fn removed_focused_tray_cancels_its_destructive_confirmation() {
        let mut state = FileTraysState::default();
        state.open(None, Some("/target".into()));
        state.accept(vec![tray("a"), tray("b")], HashMap::new());
        state.destructive = Some(false);
        state.accept(vec![tray("b")], HashMap::new());
        assert_eq!(state.focused.as_deref(), Some("b"));
        assert!(
            state.destructive.is_none(),
            "a deleted tray's confirmation must not target its neighbor"
        );
    }

    #[test]
    fn finish_editing_before_adding_to_a_tray() {
        let mut state = FileTraysState::default();
        state.open(Some(vec![]), None);
        state.accept(vec![tray("a")], HashMap::new());
        assert!(state.can_collect());
        state.creating = true;
        assert!(!state.can_collect());
        state.creating = false;
        state.renaming = true;
        assert!(!state.can_collect());
        state.renaming = false;
        state.destructive = Some(false);
        assert!(!state.can_collect());
    }

    #[test]
    fn refresh_keeps_an_explicitly_empty_selection_empty() {
        let mut state = FileTraysState::default();
        state.open(None, Some("/target".into()));
        state.accept(vec![tray("a")], HashMap::new());
        assert!(state.selected.contains("a"));
        state.selected.clear();
        state.accept(vec![tray("a"), tray("b")], HashMap::new());
        assert!(state.selected.is_empty());
        assert!(!state.can_transfer());
    }
}
