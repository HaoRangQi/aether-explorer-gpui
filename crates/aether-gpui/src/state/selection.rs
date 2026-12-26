use std::collections::HashSet;
use std::hash::Hash;
use std::sync::Arc;

#[derive(Clone, Debug)]
pub struct Selection<K: Eq + Hash> {
    pub selected: Arc<HashSet<K>>,
    pub anchor: Option<K>,
    pub focused: Option<K>,
}
impl<K: Eq + Hash + Clone> Default for Selection<K> {
    fn default() -> Self {
        Self {
            selected: Arc::default(),
            anchor: None,
            focused: None,
        }
    }
}
impl<K: Eq + Hash + Clone> Selection<K> {
    // 拖拽和标签页可以保留旧选区；增量选择才复制，整组选区替换不复制旧键。
    pub fn selected_mut(&mut self) -> &mut HashSet<K> {
        Arc::make_mut(&mut self.selected)
    }

    pub fn click(&mut self, key: K, order: &[K], command: bool, shift: bool) {
        if shift {
            if let (Some(start), Some(end)) = (
                self.anchor
                    .as_ref()
                    .and_then(|k| order.iter().position(|x| x == k)),
                order.iter().position(|x| x == &key),
            ) {
                let range = order[start.min(end)..=start.max(end)].iter().cloned();
                if command {
                    self.selected_mut().extend(range);
                } else {
                    self.selected = Arc::new(range.collect());
                }
            } else {
                self.selected_mut().insert(key.clone());
                self.anchor = Some(key.clone());
            }
        } else if command {
            let selected = self.selected_mut();
            if !selected.remove(&key) {
                selected.insert(key.clone());
            }
            if self.anchor.is_none() {
                self.anchor = Some(key.clone());
            }
        } else {
            self.selected = Arc::new(HashSet::from([key.clone()]));
            self.anchor = Some(key.clone());
        }
        self.focused = Some(key);
    }
    pub fn retain_visible(&mut self, order: &[K]) {
        if self.selected.is_empty() && self.anchor.is_none() && self.focused.is_none() {
            return;
        }
        let visible: HashSet<&K> = order.iter().collect();
        self.selected_mut().retain(|key| visible.contains(key));
        if self
            .focused
            .as_ref()
            .is_some_and(|key| !visible.contains(key))
        {
            self.focused = None;
        }
        if self
            .anchor
            .as_ref()
            .is_some_and(|key| !visible.contains(key))
        {
            self.anchor = None;
        }
    }
    pub fn clear(&mut self) {
        self.selected = Arc::default();
        self.focused = None;
        self.anchor = None;
    }
    pub fn all(&mut self, order: &[K]) {
        self.selected = Arc::new(order.iter().cloned().collect());
        self.focused = order.first().cloned();
        self.anchor = order.first().cloned();
    }
    pub fn invert(&mut self, order: &[K]) {
        self.selected = Arc::new(
            order
                .iter()
                .filter(|key| !self.selected.contains(*key))
                .cloned()
                .collect(),
        );
        self.retain_visible(order);
        if self.focused.is_none() {
            self.focused = order.first().cloned();
        }
        if self.anchor.is_none() {
            self.anchor = self.focused.clone();
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn click_toggle_range_and_filter_keep_identity() {
        let order = vec!["a", "b", "c", "d"];
        let mut selection = Selection::default();
        selection.click("b", &order, false, false);
        assert_eq!(*selection.selected, HashSet::from(["b"]));
        selection.click("d", &order, true, false);
        assert_eq!(*selection.selected, HashSet::from(["b", "d"]));
        selection.click("c", &order, false, true);
        assert_eq!(*selection.selected, HashSet::from(["b", "c"]));
        selection.retain_visible(&["c"]);
        assert_eq!(*selection.selected, HashSet::from(["c"]));
    }
    #[test]
    fn snapshots_share_storage_until_the_selection_changes() {
        let mut selection = Selection::default();
        let order = ["a", "b", "c"];
        selection.all(&order);
        let before = selection.clone();
        assert!(Arc::ptr_eq(&before.selected, &selection.selected));
        selection.click("a", &order, true, false);
        assert_eq!(*selection.selected, HashSet::from(["b", "c"]));
        selection.clear();
        assert_eq!(*before.selected, HashSet::from(order));
    }
    #[test]
    fn separate_panes_do_not_share_selections() {
        let mut a = Selection::default();
        let b: Selection<&str> = Selection::default();
        a.click("same.txt", &["same.txt"], false, false);
        assert!(b.selected.is_empty());
        assert_eq!(a.focused, Some("same.txt"));
    }
    #[test]
    fn inversion_uses_visible_order_and_drops_hidden_targets() {
        let mut selection = Selection::default();
        selection.all(&["a", "hidden"]);
        selection.invert(&["a", "b", "c"]);
        assert_eq!(*selection.selected, HashSet::from(["b", "c"]));
        assert_eq!(selection.focused, Some("a"));
        selection.invert(&["a", "b", "c"]);
        assert_eq!(*selection.selected, HashSet::from(["a"]));
        selection.invert(&[]);
        assert!(selection.selected.is_empty());
        assert!(selection.focused.is_none());
        assert!(selection.anchor.is_none());
    }
}
