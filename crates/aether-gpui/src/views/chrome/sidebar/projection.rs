use super::*;
use aether_core::plugins::{
    PluginRegistry,
    sidebar::{ItemIdentity, SidebarLayout},
};

pub(crate) struct CatalogItem {
    pub key: String,
    pub label: String,
    pub parent: Option<&'static str>,
    pub custom: bool,
}

impl SidebarRow {
    fn parent_key(&self) -> Option<&'static str> {
        match self.destination {
            Destination::Category(crate::state::categories::Filter::Kind(kind)) => Some(
                crate::state::categories::Filter::Family(kind.info().family)
                    .label()
                    .id,
            ),
            _ => None,
        }
    }
}

pub(crate) fn section_labels(section: Section) -> (&'static str, &'static str) {
    match section {
        Section::Favorites => ("个人收藏", "FAVORITES"),
        Section::Types => ("类型", "TYPES"),
        Section::Locations => ("位置", "LOCATIONS"),
        Section::Tags => ("标签", "TAGS"),
        Section::Devices => ("设备", "DEVICES"),
        Section::Remote => ("远程访问", "REMOTE ACCESS"),
    }
}

impl Explorer {
    fn layout_groups(&self, layout: &SidebarLayout, all: bool) -> Vec<SidebarGroup> {
        let mut catalog = self.sidebar_catalog(all);
        for item in &layout.items {
            if let Some(group) = catalog
                .iter_mut()
                .find(|group| group.section == item.section)
                && let Some(path) = item.target.resolve(&self.paths.home)
            {
                group.rows.push(SidebarRow::place(
                    format!("sidebar-custom:{}", item.id),
                    &item.key(),
                    "folder",
                    item.label.clone(),
                    Location::Local(path),
                ));
            }
        }
        let mut groups = Vec::new();
        for section in layout.ordered_sections() {
            if !all && layout.hidden_sections.contains(&section) {
                continue;
            }
            let index = catalog
                .iter()
                .position(|group| group.section == section)
                .unwrap();
            let mut group = catalog.remove(index);
            let identities = group
                .rows
                .iter()
                .map(|row| ItemIdentity {
                    id: &row.key,
                    parent: row.parent_key(),
                })
                .collect::<Vec<_>>();
            let order = layout
                .ordered_items(section, &identities, all)
                .into_iter()
                .map(str::to_owned)
                .collect::<Vec<_>>();
            let mut rows = group
                .rows
                .into_iter()
                .map(|row| (row.key.clone(), row))
                .collect::<std::collections::HashMap<_, _>>();
            group.rows = order
                .into_iter()
                .filter_map(|key| rows.remove(&key))
                .collect();
            groups.push(group);
        }
        groups
    }

    pub(super) fn sidebar_groups(&self) -> Vec<SidebarGroup> {
        let registry = PluginRegistry::from_settings(&self.settings);
        match registry.active_layout() {
            Some(layout) => self.layout_groups(layout, false),
            None => self.sidebar_catalog(false),
        }
    }

    pub(crate) fn sidebar_editor_items(
        &self,
        layout: &SidebarLayout,
        section: Section,
    ) -> Vec<CatalogItem> {
        self.layout_groups(layout, true)
            .into_iter()
            .find(|group| group.section == section)
            .unwrap()
            .rows
            .into_iter()
            .map(|row| {
                let parent = row.parent_key();
                CatalogItem {
                    custom: row.key.starts_with("custom:"),
                    key: row.key,
                    label: row.label,
                    parent,
                }
            })
            .collect()
    }

    #[cfg(all(feature = "visual-test", target_os = "macos"))]
    pub(crate) fn sidebar_keys_for_test(&self) -> Vec<(Section, Vec<String>)> {
        self.sidebar_groups()
            .into_iter()
            .map(|group| {
                (
                    group.section,
                    group.rows.into_iter().map(|row| row.key).collect(),
                )
            })
            .collect()
    }
}
