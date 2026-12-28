//! 视图只记录包身份，不持有文件或可执行能力。重载时必须从当前目录重新解析。
use super::{Pane, Tab, projection::Group};
use aether_core::{FileEntry, RequestKey};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ViewRef {
    pub plugin_id: String,
    pub package_hash: String,
}

impl Pane {
    /// 网格坐标只数文件；列表和分栏则通过 Row::Entry 取得同一个来源索引。
    pub(crate) fn visible_item(&self, position: usize) -> Option<(usize, &FileEntry)> {
        let index = *self.projected.indices.get(position)?;
        let entry = self.entries.get(index)?;
        (self.projected.keys.get(position)? == &entry.key).then_some((index, entry))
    }
}

impl Tab {
    pub(crate) fn view_for(&self, pane: usize) -> Option<&ViewRef> {
        self.browsers[self.panes[pane].browser_index]
            .file_view
            .as_ref()
    }

    pub(crate) fn choose_group(&mut self, group: Group, view: Option<ViewRef>) {
        let browser = &mut self.browsers[self.active_browser];
        browser.browsing.group = if view.is_some() { Group::None } else { group };
        browser.file_view = view;
    }

    pub(crate) fn projection_keys(&self, browser: usize) -> Vec<RequestKey> {
        self.panes
            .iter()
            .filter(|p| p.browser_index == browser)
            .map(|pane| RequestKey {
                tab_id: self.id,
                pane_id: pane.id,
                generation: pane.generation,
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::{
        ViewMode,
        projection::{ProjectionMetadata, Row, Sort, project_directory_entries},
    };
    use aether_core::{EntryKey, Location, remote::RemoteEntry};
    use aether_plugin_protocol::{PluginManifest, file_view::FileView};

    fn progress() -> ProjectionMetadata {
        let manifest = PluginManifest::parse_json(include_bytes!(
            "../../../../examples/plugin-batch-rename/aether-plugin.json"
        ))
        .unwrap();
        let view = FileView::parse(
            include_bytes!("../../../../examples/plugin-batch-rename/assets/aether-file-view.json"),
            &manifest,
        )
        .unwrap();
        ProjectionMetadata {
            file_view: Some(view.into()),
            ..Default::default()
        }
    }

    #[test]
    fn grouped_rows_grid_and_selection_share_identity_across_filter_and_reorder() {
        let dir = tempfile::tempdir().unwrap();
        let mut tab = Tab::new(Location::Local(dir.path().into()));
        let pane = tab.pane_mut();
        let mut files = vec![];
        for name in ["a.txt", "sorted-c.txt", "b.txt", "sorted-d.jpg"] {
            let path = dir.path().join(name);
            std::fs::write(&path, name).unwrap();
            files.push(FileEntry::from_path(&path).unwrap());
        }
        pane.entries = crate::state::directory_entries::DirectoryEntries::from(files).into();
        let key = pane.entries[1].key.clone();
        pane.selection.point(key.clone());
        let meta = progress();
        pane.set_projection(project_directory_entries(
            &pane.entries,
            "TXT",
            Sort::Name,
            true,
            Group::None,
            &meta,
        ));
        assert_eq!(pane.projected.indices, [1, 2, 0]);
        assert_eq!(pane.list_len(), 5);
        assert!(pane.list_entry(0).is_none() && pane.list_entry(2).is_none());
        for (i, row) in [1, 3, 4].into_iter().enumerate() {
            let (source, entry) = pane.visible_item(i).unwrap();
            assert_eq!(entry.key, pane.list_entry(row).unwrap().key);
            assert_eq!(entry.key, pane.projected.keys[i]);
            assert_eq!(entry.key, pane.entries[source].key);
        }
        assert!(pane.visible_item(3).is_none());
        assert_eq!(pane.selected_entries()[0].key, key);
        let normal = project_directory_entries(
            &pane.entries,
            "",
            Sort::Name,
            false,
            Group::None,
            &Default::default(),
        );
        pane.set_projection(normal);
        assert_eq!(pane.selected_entries()[0].key, key);
        assert_eq!(pane.list_position(&key), Some(2));
    }

    #[test]
    fn remote_entries_keep_their_connection_and_do_not_acquire_local_actions() {
        let row = RemoteEntry {
            name: "sorted-raw".into(),
            path: "/data/sorted-raw".into(),
            is_dir: false,
            is_symlink: false,
            size_bytes: None,
            modified: None,
        };
        let file = row.into_file_entry("remote-test");
        let entries = vec![file.clone()].into();
        let mut metadata = progress();
        let project = |m: &ProjectionMetadata| {
            project_directory_entries(&entries, "", Sort::Name, false, Group::None, m)
        };
        let projected = project(&metadata);
        assert!(matches!(&projected.rows[0], Row::Header(label) if label == "已整理"));
        assert_eq!(projected.keys, [EntryKey(file.key.0)]);
        assert!(!file.capabilities.rename && !file.capabilities.copy);
        metadata.directory_groups = true;
        assert!(matches!(&project(&metadata).rows[0], Row::Header(label) if label == "/data"));
    }

    #[test]
    fn miller_columns_share_one_choice_but_the_other_browser_stays_independent() {
        let here = Location::Local("/data".into());
        let mut tab = Tab::new(here.clone());
        let right = tab.set_dual(true).unwrap();
        tab.set_mode(ViewMode::Columns);
        let child = tab.expand_column(0, Location::Local("/data/child".into()));
        let view = ViewRef {
            plugin_id: "example.progress".into(),
            package_hash: "a".repeat(64),
        };
        tab.choose_group(Group::None, Some(view.clone()));
        assert_eq!(tab.view_for(child), Some(&view));
        assert_eq!(tab.view_for(0), Some(&view));
        assert!(tab.view_for(right).is_none());
        let keys = tab.projection_keys(tab.active_browser);
        assert_eq!(keys.len(), 2);
        assert!(
            keys.iter()
                .all(|key| key.pane_id != tab.panes[right].id && tab.accepts(*key))
        );
        tab.choose_group(Group::Name, None);
        assert!(tab.view_for(child).is_none());
        assert_eq!(tab.browser_for(0).group, Group::Name);
    }
}
